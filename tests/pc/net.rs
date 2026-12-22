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

/// Our own place in the network.
pub const US: [u8; 6] = [2, 0, 0, 0, 0, 1];
pub const OUR_ADDRESS: [u8; 4] = [10, 9, 8, 1];
/// What the PC gets from our DHCP.
pub const PC_ADDRESS: [u8; 4] = [10, 9, 8, 77];

/// The checksum of IP, ICMP and UDP. 0 over something that has its checksum already.
pub fn checksum(bytes: &[u8]) -> u16 {
    let words = bytes.chunks(2).map(|w| u32::from(w[0]) << 8 | u32::from(*w.get(1).unwrap_or(&0)));
    let mut sum: u32 = words.sum();
    while sum > 0xffff {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

/// An IP packet in a frame from us.
pub fn packet(to: [u8; 6], address: [u8; 4], kind: u8, data: &[u8]) -> Vec<u8> {
    let length = (20 + data.len() as u16).to_be_bytes();
    let mut ip = vec![0x45, 0, length[0], length[1], 0, 0, 0, 0, 64, kind, 0, 0];
    ip.extend(OUR_ADDRESS);
    ip.extend(address);
    let sum = checksum(&ip).to_be_bytes();
    ip[10..12].copy_from_slice(&sum);
    [&to[..], &US, &[8, 0], &ip, data].concat()
}

/// Puts the right checksum into an ICMP message.
pub fn icmp(mut data: Vec<u8>) -> Vec<u8> {
    data[2..4].fill(0);
    let sum = checksum(&data).to_be_bytes();
    data[2..4].copy_from_slice(&sum);
    data
}

/// A UDP message from us, with its checksum.
pub fn udp(to: [u8; 6], address: [u8; 4], ports: (u16, u16), data: &[u8]) -> Vec<u8> {
    let length = 8 + data.len() as u16;
    let mut all: Vec<u8> = [OUR_ADDRESS, address].concat();
    all.extend([0, 17]);
    for number in [length, ports.0, ports.1, length, 0] {
        all.extend(number.to_be_bytes());
    }
    all.extend(data);
    let sum = checksum(&all).to_be_bytes();
    all[18..20].copy_from_slice(&sum);
    packet(to, address, 17, &all[12..])
}

impl Net {
    /// Gives the PC its address, as a DHCP server does.
    pub fn give_address(&self, pc: &mut Pc) {
        let question = |kind: u8| {
            move |f: &[u8]| f.len() > 300 && f[12..14] == [8, 0] && f[23] == 17 && f[36..38] == [0, 67] && f[284] == kind
        };
        // The first question gets lost.
        self.wait(pc, question(1));
        for (kind, answer) in [(1, 2), (3, 5)] {
            let asked = self.wait(pc, question(kind));
            assert_eq!(checksum(&asked[14..34]), 0, "the checksum of IP");
            assert_eq!(asked[70..76], PC);
            if kind == 3 {
                assert_eq!(asked[285..297], [50, 4, 10, 9, 8, 77, 54, 4, 10, 9, 8, 1]);
            }
            let mut data = asked[42..282].to_vec();
            data[0] = 2;
            data[16..20].copy_from_slice(&PC_ADDRESS);
            data.extend([53, 1, answer, 54, 4, 10, 9, 8, 1, 51, 4, 0, 0, 14, 16]);
            data.extend([1, 4, 255, 255, 255, 0, 3, 4, 10, 9, 8, 1, 6, 4, 10, 9, 8, 1, 255]);
            self.send(&udp(ALL, [255; 4], (67, 68), &data));
        }
    }

    /// Asks who has the PC's address, and checks the answer.
    pub fn ask_for_pc(&self, pc: &mut Pc) {
        let mut ask = [&ALL[..], &US, &[8, 6, 0, 1, 8, 0, 6, 4, 0, 1], &US, &OUR_ADDRESS, &[0; 6], &PC_ADDRESS].concat();
        ask.resize(60, 0);
        self.send(&ask);
        let answer = self.wait(pc, |f| f[12..14] == [8, 6] && f[20..22] == [0, 2]);
        assert_eq!(answer[..12], [US, PC].concat());
        assert_eq!(answer[22..42], [&PC[..], &PC_ADDRESS, &US, &OUR_ADDRESS].concat());
    }
}

/// A web server on this PC, which QEMU's network has at 10.0.2.2. It answers everything with `body`, and gives
/// back its port. It ends with the test.
pub fn serve(body: String) -> u16 {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = server.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for client in server.incoming() {
            let (mut client, body) = (client.unwrap(), body.clone());
            std::thread::spawn(move || {
                let mut asked = Vec::new();
                let mut bytes = [0; 1024];
                while !asked.ends_with(b"\r\n\r\n") {
                    match client.read(&mut bytes) {
                        Ok(count) if count > 0 => asked.extend(&bytes[..count]),
                        _ => return,
                    }
                }
                let _ = write!(client, "HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len());
            });
        }
    });
    port
}
