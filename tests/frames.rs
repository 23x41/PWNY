//! Frames on Linux: what `sniff` says about each kind, and damaged ones. See `tests/frames/show.pwny`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn program() -> PathBuf {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("frames_show");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/frames/show.pwny");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    program
}

fn run(program: &Path, first: u8, frame: &[u8]) -> String {
    let shows = if first == 0 { Stdio::piped() } else { Stdio::null() };
    let mut child = Command::new(program).stdin(Stdio::piped()).stdout(shows).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(&[&[first], frame].concat()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{first}: {} {}", String::from_utf8_lossy(&out.stderr), out.status);
    String::from_utf8(out.stdout).unwrap()
}

fn frame(kind: u16, data: &[u8]) -> Vec<u8> {
    [&[7, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0], &kind.to_be_bytes()[..], data].concat()
}

/// From 10.9.8.77 to 1.2.3.4. `flags` are those of packets in several parts.
fn ip(carries: u8, flags: u16, data: &[u8]) -> Vec<u8> {
    let total = (20 + data.len() as u16).to_be_bytes();
    let flags = flags.to_be_bytes();
    let header = [0x45, 0, total[0], total[1], 0, 0, flags[0], flags[1], 64, carries, 0, 0, 10, 9, 8, 77, 1, 2, 3, 4];
    frame(0x0800, &[&header[..], data].concat())
}

/// From fe80::1 to 2001:db8::2
fn long(carries: u8, data: &[u8]) -> Vec<u8> {
    let mut header = vec![0x60, 0, 0, 0];
    header.extend((data.len() as u16).to_be_bytes());
    header.extend([carries, 64, 0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    header.extend([0x20, 1, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2]);
    frame(0x86dd, &[&header, data].concat())
}

fn udp(from: u16, to: u16, data: &[u8]) -> Vec<u8> {
    [&from.to_be_bytes()[..], &to.to_be_bytes(), &(8 + data.len() as u16).to_be_bytes(), &[0, 0], data].concat()
}

fn tcp(says: u8, data: &[u8]) -> Vec<u8> {
    [&[0xc0, 0, 0, 80, 0, 0, 0, 1, 0, 0, 0, 2, 0x50, says, 1, 0, 0, 0, 0, 0][..], data].concat()
}

fn dhcp(kind: u8, options: &[u8]) -> Vec<u8> {
    let mut data = vec![0; 236];
    data[16..20].copy_from_slice(&[10, 9, 8, 77]);
    data[28] = 5;
    data.extend([0x63, 0x82, 0x53, 0x63, 0, 53, 1, kind]);
    data.extend(options);
    data.push(255);
    udp(68, 67, &data)
}

fn frames() -> Vec<(Vec<u8>, &'static str)> {
    let name = |flags: u16, records: u16| {
        let mut data = vec![0, 7];
        data.extend(flags.to_be_bytes());
        data.extend([0, 1]);
        data.extend(records.to_be_bytes());
        data.extend(b"\0\0\0\0\x05chess\x07example\0\0\x0f\0\x01");
        data
    };
    let arp = |does: u8| frame(0x0806, &[0, 1, 8, 0, 6, 4, 0, does, 9, 0, 0, 0, 0, 0, 10, 9, 8, 1, 0, 0, 0, 0, 0, 0, 10, 9, 8, 2]);
    let around = [17, 0, 0, 0, 0, 0, 0, 0];
    vec![
        (frame(0x88b5, b"chess"), "<9> > <7>  kind 88b5, 19 bytes"),
        (frame(0x0800, b"chess"), "<9> > <7>  broken, 19 bytes"),
        (arp(1), "ARP  who has 10.9.8.2? asks 10.9.8.1"),
        (arp(2), "ARP  10.9.8.1 is at <9>"),
        (ip(6, 0, &tcp(2, b"")), "10.9.8.77:49152 > 1.2.3.4:80  TCP  start"),
        (ip(6, 0, &tcp(18, b"")), "10.9.8.77:49152 > 1.2.3.4:80  TCP  start, answer"),
        (ip(6, 0, &tcp(25, b"abc")), "10.9.8.77:49152 > 1.2.3.4:80  TCP  3 bytes, end"),
        (ip(6, 0, &tcp(4, b"")), "10.9.8.77:49152 > 1.2.3.4:80  TCP  reset"),
        (ip(6, 0, &tcp(16, b"GET /\x07 HTTP/1.1\r\nHost: b\r\n")), "10.9.8.77:49152 > 1.2.3.4:80  TCP  26 bytes: GET /"),
        (ip(17, 0, &udp(5, 53, &name(0x0100, 0))), "10.9.8.77:5 > 1.2.3.4:53  DNS  asks for chess.example MX"),
        (ip(17, 0, &udp(53, 5, &name(0x8180, 1))), "10.9.8.77:53 > 1.2.3.4:5  DNS  answers chess.example MX: 1 record"),
        (ip(17, 0, &udp(53, 5, &name(0x8183, 0))), "10.9.8.77:53 > 1.2.3.4:5  DNS  answers chess.example MX: no such name"),
        (ip(17, 0, &udp(53, 5, &name(0x8182, 0))), "10.9.8.77:53 > 1.2.3.4:5  DNS  answers chess.example MX: error 2"),
        (ip(17, 0, &udp(53, 5, b"chess")), "10.9.8.77:53 > 1.2.3.4:5  UDP  5 bytes"),
        (ip(17, 0, &dhcp(1, &[])), "10.9.8.77:68 > 1.2.3.4:67  DHCP  who has an address for <5>?"),
        (ip(17, 0, &dhcp(2, &[])), "10.9.8.77:68 > 1.2.3.4:67  DHCP  offers 10.9.8.77"),
        (ip(17, 0, &dhcp(3, &[50, 4, 1, 1, 1, 1])), "10.9.8.77:68 > 1.2.3.4:67  DHCP  wants 1.1.1.1"),
        (ip(17, 0, &dhcp(5, &[])), "10.9.8.77:68 > 1.2.3.4:67  DHCP  gives 10.9.8.77"),
        (ip(1, 0, &[8, 0, 0, 0, 0, 1, 0, 3, 1, 2]), "10.9.8.77 > 1.2.3.4  ICMP  ping 3, 2 bytes"),
        (ip(1, 0, &[0, 0, 0, 0, 0, 1, 0, 3]), "10.9.8.77 > 1.2.3.4  ICMP  answer to ping 3, 0 bytes"),
        (ip(1, 0, &[3, 3, 0, 0, 0, 0, 0, 0]), "10.9.8.77 > 1.2.3.4  ICMP  nobody listens"),
        // The first part of several has the ports, and the others don't.
        (ip(17, 0x2000, &udp(5, 6, b"1234")), "10.9.8.77:5 > 1.2.3.4:6  UDP  4 bytes"),
        (ip(17, 1, &udp(5, 6, b"1234")), "10.9.8.77 > 1.2.3.4  a later part, 12 bytes"),
        (ip(47, 0, b"123"), "10.9.8.77 > 1.2.3.4  protocol 47, 3 bytes"),
        (long(17, &udp(5, 6, b"abc")), "[fe80::1]:5 > [2001:db8::2]:6  UDP  3 bytes"),
        (long(0, &[&around[..], &udp(5, 6, b"abc")].concat()), "[fe80::1]:5 > [2001:db8::2]:6  UDP  3 bytes"),
        (long(58, &[128, 0, 0, 0, 0, 1, 0, 9]), "fe80::1 > 2001:db8::2  ICMPv6  ping 9, 0 bytes"),
        (long(58, &[&[135, 0, 0, 0, 0, 0, 0, 0][..], &[0; 15], &[1]].concat()), "fe80::1 > 2001:db8::2  ICMPv6  who has ::1?"),
    ]
}

#[test]
fn shows_frames_and_survives_damage() {
    let program = program();
    let frames = frames();
    for (frame, says) in &frames {
        let shown = run(&program, 0, frame);
        assert_eq!(shown, *says);
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((frame, _)) = frames.get(i) else { break };
                run(&program, i as u8 + 1, frame);
            });
        }
    });
}
