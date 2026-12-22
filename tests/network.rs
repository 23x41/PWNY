//! PwnSlopSy's network card. The tests are the other end of its cable. Needs `qemu-system-x86_64`.

mod pc;

use pc::net::{checksum, icmp, packet, udp, Net, ALL, CABLE, PC, PC_ADDRESS, US};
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

/// An address by DHCP, then pings in both directions, and names.
#[test]
fn talks_to_the_network() {
    let image = build("net_talks", OS);
    let net = Net::new(&image);
    let mut pc = Pc::start(&image, &[IMITATED, CABLE].concat());
    pc.wait("pwny> ");
    net.give_address(&mut pc);
    net.ask_for_pc(&mut pc);
    pc.send("net\r");
    pc.wait("address 10.9.8.77, mask 255.255.255.0\ngateway 10.9.8.1, names from 10.9.8.1");

    // We ping. An odd length needs care with the checksum, and the longest one has to fit.
    for length in [8, 9, 64, 1480] {
        let ask = icmp((0..length).map(|i| if i == 0 { 8 } else if i == 1 { 0 } else { i as u8 }).collect());
        net.send(&packet(PC, PC_ADDRESS, 1, &ask));
        let answer = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 1);
        assert_eq!(answer[..12], [US, PC].concat());
        assert_eq!((checksum(&answer[14..34]), checksum(&answer[34..34 + length])), (0, 0));
        assert_eq!(answer[34], 0);
        assert_eq!(answer[38..34 + length], ask[4..]);
    }

    // It pings somebody far away, which goes through us. The second answer is broken.
    pc.send("ping 1.2.3.4\r");
    for turn in 1..=4 {
        let ask = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 1);
        assert_eq!((&ask[..6], &ask[30..34]), (&US[..], &[1, 2, 3, 4][..]));
        assert_eq!((checksum(&ask[34..98]), ask[41]), (0, turn));
        let mut answer = ask[34..98].to_vec();
        answer[0] = 0;
        answer = icmp(answer);
        if turn == 2 {
            answer[20] ^= 1;
        }
        net.send(&packet(PC, PC_ADDRESS, 1, &answer));
        pc.wait(if turn == 2 { "1.2.3.4 doesn't answer" } else { "1.2.3.4 answers after" });
    }

    // Names: one that has another name first, one that doesn't exist, and broken answers.
    let other = [&[0xc0, 12, 0, 5, 0, 1, 0, 0, 0, 9, 0, 4, 1, b'x', 0xc0, 12][..]].concat();
    let found = [&[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 9, 0, 4, 93, 184, 7, 9][..]].concat();
    let long = [&[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 9, 0xff, 0xff, 1, 2, 3, 4][..]].concat();
    for (count, answers, says) in [
        (2, [other, found].concat(), "93.184.7.9\n"),
        (0, vec![], "there is no address for this name"),
        (9, long, "there is no address for this name"),
        (0xffff, vec![0xff; 1000], "there is no address for this name"),
        (1, vec![0xc0], "there is no address for this name"),
    ] {
        pc.send("host knight.example.com\r");
        let ask = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 17 && f[36..38] == [0, 53]);
        assert_eq!(ask[54..78], *b"\x06knight\x07example\x03com\0\0\x01\0\x01");
        let mut data = ask[42..78].to_vec();
        data[2] = 0x81;
        data[6..8].copy_from_slice(&(count as u16).to_be_bytes());
        data.extend(answers);
        let port = u16::from_be_bytes([ask[34], ask[35]]);
        // One with a wrong number and one from a wrong port don't count.
        let mut wrong = data.clone();
        wrong[0] ^= 1;
        net.send(&udp(PC, PC_ADDRESS, (53, port), &wrong));
        net.send(&udp(PC, PC_ADDRESS, (54, port), &data));
        net.send(&udp(PC, PC_ADDRESS, (53, port), &data));
        pc.wait(says);
        pc.wait("pwny> ");
    }
    pc.send("host two..dots\r");
    pc.wait("this isn't a name");
}

/// Frames with random damage. The system has to go on as before.
#[test]
fn survives_broken_frames() {
    let image = build("net_broken", OS);
    let net = Net::new(&image);
    let mut pc = Pc::start(&image, &[IMITATED, CABLE].concat());
    pc.wait("pwny> ");
    net.give_address(&mut pc);
    let mut random = 1337u64;
    let mut next = |below: usize| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (random >> 33) as usize % below
    };
    for i in 0..4000 {
        let data: Vec<u8> = (0..next(1400)).map(|_| next(256) as u8).collect();
        let mut frame = match i % 4 {
            0 => packet(PC, PC_ADDRESS, 1, &icmp([&[8, 0, 0, 0][..], &data].concat())),
            1 => udp(PC, PC_ADDRESS, (53, 49152 + next(16384) as u16), &data),
            2 => udp(ALL, [255; 4], (67, 68), &data),
            _ => [&PC[..], &US, &[8, 6, 0, 1, 8, 0, 6, 4, 0, 1], &data].concat(),
        };
        for _ in 0..next(4) {
            let at = next(frame.len().min(60));
            frame[at] = next(256) as u8;
        }
        frame.truncate(14 + next(frame.len()));
        net.send(&frame);
        // Don't let its answers pile up, and give it time to look.
        while i % 32 == 31 && net.receive().is_some() {}
    }
    net.ask_for_pc(&mut pc);
    pc.send("net\r");
    pc.wait("card 52:54:00:12:34:56, ");
    pc.wait("address 10.9.8.77, mask 255.255.255.0");
    // About one in seven has a damaged address, and the card leaves those out. The others all arrived.
    let (_, count) = pc.got.rsplit_once("34:56, ").unwrap();
    let count: u32 = count.split(' ').next().unwrap().parse().unwrap();
    assert!(count > 3400, "only {count} arrived");
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// The network that QEMU itself has.
#[test]
fn gets_an_address_from_qemu() {
    let options = [IMITATED, &["-nic", "user,model=e1000"]].concat();
    let mut pc = Pc::start(&build("net_qemu", OS), &options);
    pc.wait("pwny> ");
    pc.send("ping 10.0.2.2\r");
    for _ in 0..4 {
        pc.wait("10.0.2.2 answers after");
    }
    pc.send("net\r");
    pc.wait("address 10.0.2.15, mask 255.255.255.0\ngateway 10.0.2.2, names from 10.0.2.3");
    // Itself, too.
    pc.send("ping 10.0.2.15\r");
    pc.wait("10.0.2.15 answers after less than 1 ms");
}
