//! PwnSlopSy's network card. The tests are the other end of its cable. Needs `qemu-system-x86_64`.

mod pc;

use pc::net::{Net, ALL, CABLE, PC};
use pc::{build, Pc, IMITATED};

const OS: &str = "os/pwnslopsy.pwny";

#[test]
fn works_without_a_card() {
    let options = [IMITATED, &["-nic", "none"]].concat();
    let mut pc = Pc::start(&build("net_none", OS), &options);
    pc.wait("pwny> ");
    pc.send("net\r");
    pc.wait("no network card that we know");
}

#[test]
fn receives_frames() {
    let image = build("net_frames", OS);
    let net = Net::new(&image);
    let mut pc = Pc::start(&image, &[IMITATED, CABLE].concat());
    pc.wait("pwny> ");
    pc.send("net\r");
    pc.wait("card 52:54:00:12:34:56, 0 frames received");
    // More than the ring has places. Every third one is for somebody else.
    for i in 0..300 {
        let to = [PC, ALL, [2, 0, 0, 0, 0, 9]][i % 3];
        let mut frame = [&to[..], &[2, 0, 0, 0, 0, 1], &[0x88, 0xb5]].concat();
        frame.resize(60 + i * 4, 0x55);
        net.send(&frame);
    }
    std::thread::sleep(std::time::Duration::from_secs(2));
    pc.send("net\r");
    pc.wait("card 52:54:00:12:34:56, 200 frames received");
}
