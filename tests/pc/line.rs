//! A bad line between two virtual PCs. It loses frames, doubles them, damages them and lets them overtake each other. It also gives both
//! PCs an address, and that goes over the same line.

use super::net::{udp, ALL};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// How bad a line is. The first four are frames of 1000.
#[derive(Clone, Copy)]
pub struct Bad {
    pub lost: u32,
    pub doubled: u32,
    pub damaged: u32,
    /// These take up to `late` longer, so others overtake them.
    pub mixed: u32,
    pub late: Duration,
    pub delay: Duration,
    /// The same seed makes the same decisions. But the PCs run in real time, so no two runs are the same.
    pub seed: u64,
}

/// What has happened to the frames so far.
#[derive(Default, Debug)]
pub struct Count {
    pub frames: AtomicU32,
    pub lost: AtomicU32,
    pub doubled: AtomicU32,
    pub damaged: AtomicU32,
    pub overtaken: AtomicU32,
}

pub struct Line {
    pub count: Arc<Count>,
    stop: Arc<AtomicBool>,
    sides: Vec<JoinHandle<()>>,
}

/// The addresses that the two PCs get.
pub const ADDRESSES: [&str; 2] = ["10.9.8.77", "10.9.8.78"];

/// Options for QEMU that lead the cable of PC 0 or 1 to the line.
pub fn cable(which: usize) -> [String; 4] {
    [
        "-netdev".into(),
        "dgram,id=net,local.type=unix,local.path=net_pc,remote.type=unix,remote.path=net_test".into(),
        "-device".into(),
        format!("e1000,netdev=net,mac=52:54:00:12:34:{}", 60 + which),
    ]
}

impl Line {
    /// Both PCs have to start after this, from these images in two different folders.
    pub fn new(images: [&Path; 2], bad: Bad) -> Line {
        let current = std::env::current_dir().unwrap();
        let ends = images.map(|image| {
            let dir = image.parent().unwrap();
            // The path of a socket has to be short.
            let dir = dir.strip_prefix(&current).unwrap_or(dir);
            for name in ["net_pc", "net_test"] {
                let _ = fs::remove_file(dir.join(name));
            }
            (Arc::new(UnixDatagram::bind(dir.join("net_test")).unwrap()), dir.join("net_pc"))
        });
        let (count, stop) = (Arc::new(Count::default()), Arc::new(AtomicBool::new(false)));
        let sides = (0..2)
            .map(|which| {
                let (from, to) = (ends[which].clone(), ends[1 - which].clone());
                let (count, stop) = (count.clone(), stop.clone());
                thread::spawn(move || carry(which, from, to, bad, &count, &stop))
            })
            .collect();
        Line { count, stop, sides }
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        self.sides.drain(..).for_each(|side| drop(side.join()));
    }
}

type End = (Arc<UnixDatagram>, PathBuf);

/// Carries everything from one PC to the other, until the line ends.
fn carry(which: usize, from: End, to: End, bad: Bad, count: &Count, stop: &AtomicBool) {
    let mut luck = bad.seed * 2 + which as u64;
    let mut random = |below: u32| {
        luck = luck.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (luck >> 33) as u32 % below
    };
    // What is on its way: when it arrives, its number, whether it goes back to where it came from, and the frame.
    let mut under_way: BinaryHeap<Reverse<(Instant, u32, bool, Vec<u8>)>> = BinaryHeap::new();
    let (mut number, mut newest) = (0, 0);
    let mut buffer = vec![0; 4096];
    while !stop.load(Relaxed) {
        while under_way.peek().is_some_and(|next| next.0 .0 <= Instant::now()) {
            let Reverse((_, number, back, frame)) = under_way.pop().unwrap();
            if number < newest {
                count.overtaken.fetch_add(1, Relaxed);
            }
            newest = newest.max(number);
            let end = if back { &from } else { &to };
            // Nobody may be there yet, or any more.
            let _ = end.0.send_to(&frame, &end.1);
        }
        let now = Instant::now();
        let wait = under_way.peek().map_or(Duration::from_millis(20), |next| next.0 .0.saturating_duration_since(now));
        from.0.set_read_timeout(Some(wait.max(Duration::from_micros(50)))).unwrap();
        let Ok(length) = from.0.recv(&mut buffer) else { continue };
        let (mut frame, back) = match give_address(which, &buffer[..length]) {
            Some(answer) => (answer, true),
            None => (buffer[..length].to_vec(), false),
        };
        count.frames.fetch_add(1, Relaxed);
        if random(1000) < bad.lost {
            count.lost.fetch_add(1, Relaxed);
            continue;
        }
        // One wrong bit in what a checksum covers: everything behind the header of an IP packet.
        if frame[12..14] == [8, 0] && frame.len() > 34 && random(1000) < bad.damaged {
            let length = u16::from_be_bytes([frame[16], frame[17]]) as u32;
            frame[34 + random(length - 20) as usize] ^= 1 << random(8);
            count.damaged.fetch_add(1, Relaxed);
        }
        let times = if random(1000) < bad.doubled { 2 } else { 1 };
        count.doubled.fetch_add(times - 1, Relaxed);
        for _ in 0..times {
            let late = if random(1000) < bad.mixed { bad.late * random(1000) / 1000 } else { Duration::ZERO };
            number += 1;
            under_way.push(Reverse((Instant::now() + bad.delay + late, number, back, frame.clone())));
        }
    }
}

/// The answer of a DHCP server, if a PC asks for one.
fn give_address(which: usize, frame: &[u8]) -> Option<Vec<u8>> {
    if frame.len() < 285 || frame[12..14] != [8, 0] || frame[23] != 17 || frame[36..38] != [0, 67] {
        return None;
    }
    let answer = if frame[284] == 1 { 2 } else { 5 };
    let mut data = frame[42..282].to_vec();
    data[0] = 2;
    data[16..20].copy_from_slice(&[10, 9, 8, 77 + which as u8]);
    data.extend([53, 1, answer, 54, 4, 10, 9, 8, 1, 51, 4, 0, 0, 14, 16, 1, 4, 255, 255, 255, 0, 255]);
    Some(udp(ALL, [255; 4], (67, 68), &data))
}
