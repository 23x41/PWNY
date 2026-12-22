//! The other end of a virtual PC's network cable: every frame is one message on a socket.

use super::Pc;
use std::os::unix::net::UnixDatagram;
use std::path::Path;
use std::time::{Duration, Instant};
use std::fs;

/// Options for QEMU that lead the cable to `Net`.
pub const CABLE: &[&str] = &[
    "-netdev",
    "dgram,id=net,local.type=unix,local.path=net_pc,remote.type=unix,remote.path=net_test",
    "-device",
    "e1000,netdev=net,mac=52:54:00:12:34:56",
];
pub const PC: [u8; 6] = [0x52, 0x54, 0, 0x12, 0x34, 0x56];
pub const ALL: [u8; 6] = [0xff; 6];

pub struct Net {
    socket: UnixDatagram,
    to: std::path::PathBuf,
}

impl Net {
    /// `image` is the disk of the PC, which has to start after this, with `CABLE`.
    pub fn new(image: &Path) -> Net {
        let dir = image.parent().unwrap();
        // The path of a socket has to be short.
        let dir = dir.strip_prefix(std::env::current_dir().unwrap()).unwrap_or(dir);
        for name in ["net_pc", "net_test"] {
            let _ = fs::remove_file(dir.join(name));
        }
        let socket = UnixDatagram::bind(dir.join("net_test")).unwrap();
        socket.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        Net { socket, to: dir.join("net_pc") }
    }

    pub fn send(&self, frame: &[u8]) {
        self.socket.send_to(frame, &self.to).unwrap();
    }

    /// The next frame from the PC, if one comes soon.
    pub fn receive(&self) -> Option<Vec<u8>> {
        let mut frame = vec![0; 4096];
        let length = self.socket.recv(&mut frame).ok()?;
        frame.truncate(length);
        Some(frame)
    }

    /// Waits for a frame that `right` accepts.
    pub fn wait(&self, pc: &mut Pc, right: impl Fn(&[u8]) -> bool) -> Vec<u8> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(20) {
            match self.receive() {
                Some(frame) if right(&frame) => return frame,
                _ => {}
            }
        }
        pc.wait_up_to("(no such frame came)", 0);
        unreachable!()
    }
}
