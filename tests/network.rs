//! PwnSlopSy's network card. The tests are the other end of its cable. Needs `qemu-system-x86_64`.

mod pc;

use pc::net::{checksum, icmp, names_answer, packet, packet_from, serve, udp, Net, Peer, Segment, ALL, ANSWER, CABLE, END, OUR_ADDRESS, PC, PC_ADDRESS, RESET, START, US};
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
        net.send(&from([1, 2, 3, 4], &answer));
        pc.wait(if turn == 2 { "1.2.3.4 doesn't answer" } else { "1.2.3.4 answers after" });
    }
    pc.wait("4 sent, 3 answered, 1 lost. It took ");

    // Names: one that has another name first, one that doesn't exist, and broken answers.
    let other = [&[0xc0, 12, 0, 5, 0, 1, 0, 0, 0, 9, 0, 4, 1, b'x', 0xc0, 12][..]].concat();
    let found = [&[0xc0, 48, 0, 1, 0, 1, 0, 0, 0, 9, 0, 4, 93, 184, 7, 9][..]].concat();
    let long = [&[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 9, 0xff, 0xff, 1, 2, 3, 4][..]].concat();
    let circle = [0xc0, 36, 0, 1, 0, 1, 0, 0, 0, 9, 0, 4, 1, 2, 3, 4];
    let ask_name = |pc: &mut Pc, letter: char| {
        pc.send(&format!("host {letter}night.example.com\r"));
        let ask = net.wait(pc, |f| f[12..14] == [8, 0] && f[23] == 17 && f[36..38] == [0, 53]);
        assert_eq!(ask[54..78], *format!("\x06{letter}night\x07example\x03com\0\0\x01\0\x01").as_bytes());
        (u16::from_be_bytes([ask[34], ask[35]]), ask[42..78].to_vec())
    };
    let nonsense = "the answer makes no sense";
    for (letter, count, answers, says) in [
        ('k', 2, [other, found].concat(), "93.184.7.9\n"),
        ('n', 0, vec![], "there is no address for this name"),
        ('b', 9, long, nonsense),
        ('r', 0xffff, vec![0xff; 1000], nonsense),
        ('q', 1, vec![0xc0], nonsense),
        ('p', 1, circle.to_vec(), nonsense),
    ] {
        let (port, asked) = ask_name(&mut pc, letter);
        let data = names_answer(&asked, 0x8180, count, &answers);
        // One with a wrong number, one from a wrong port and one about another name don't count.
        for at in [0, 14] {
            let mut wrong = names_answer(&asked, 0x8180, 1, &[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 9, 0, 4, 6, 6, 6, 6]);
            wrong[at] ^= 1;
            net.send(&udp(PC, PC_ADDRESS, (53, port), &wrong));
        }
        net.send(&udp(PC, PC_ADDRESS, (54, port), &data));
        net.send(&udp(PC, PC_ADDRESS, (53, port), &data));
        pc.wait(says);
        pc.wait("pwny> ");
    }
    assert!(!pc.got.contains("6.6.6.6"));

    // Too long for a packet, so it asks again over a connection. The answer comes in two pieces.
    let (port, asked) = ask_name(&mut pc, 'l');
    net.send(&udp(PC, PC_ADDRESS, (53, port), &names_answer(&asked, 0x8380, 0, &[])));
    let mut peer = Peer::accept(&net, &mut pc, 53, 1);
    let heard = loop {
        let heard = peer.hear(&mut pc);
        if !heard.data.is_empty() {
            break heard;
        }
    };
    assert_eq!((heard.data[..2].to_vec(), heard.data.len()), (vec![0, 36], 38));
    peer.wanted = peer.wanted.wrapping_add(38);
    let text = [&[0xc0, 12, 0, 16, 0, 1, 0, 0, 0, 9, 0, 8][..], b"\x07padding"].concat();
    let records = [text.repeat(60), vec![0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 9, 0, 4, 7, 7, 7, 7]].concat();
    let answer = names_answer(&heard.data[2..], 0x8180, 61, &records);
    let answer = [&(answer.len() as u16).to_be_bytes()[..], &answer].concat();
    peer.send(0, &answer[..1]);
    peer.send(0, &answer[1..1000]);
    peer.send(0, &answer[1000..]);
    pc.wait("7.7.7.7\n");
    // What it knows already, it doesn't ask again.
    pc.send("host Lnight.example.com.\r");
    pc.wait("7.7.7.7\n");
    pc.send("host two..dots\r");
    pc.wait("this isn't a name");
}

/// Three servers for names, of which some don't answer, and aliases.
#[test]
fn finds_names() {
    let image = build("net_names", OS);
    let net = Net::new(&image);
    let mut pc = Pc::start(&image, &[IMITATED, CABLE].concat());
    pc.wait("pwny> ");
    let servers = [[10, 9, 8, 1], [10, 9, 8, 2], [10, 9, 8, 3]];
    net.give_address_and(&mut pc, &servers);
    // The next question for a name: which server it is for, its port, and the question. We also say that all servers have our card.
    let question = |pc: &mut Pc| loop {
        let frame = net.wait(pc, |f| f[12..14] == [8, 6] || f[12..14] == [8, 0] && f[23] == 17 && f[36..38] == [0, 53]);
        if frame[12..14] == [8, 0] {
            let end = 42 + u16::from_be_bytes([frame[38], frame[39]]) as usize - 8;
            return (frame[33], u16::from_be_bytes([frame[34], frame[35]]), frame[42..end].to_vec());
        }
        if frame[20..22] == [0, 1] {
            let head = [&PC[..], &US, &[8, 6, 0, 1, 8, 0, 6, 4, 0, 2], &US, &frame[38..42], &PC, &PC_ADDRESS, &[0; 18]].concat();
            net.send(&head);
        }
    };
    let answer = |server: u8, port: u16, data: &[u8]| {
        net.send(&packet_from([10, 9, 8, server], udp(PC, PC_ADDRESS, (53, port), data)));
    };
    let wire = |name: &str| -> Vec<u8> {
        let parts = name.split('.').flat_map(|p| [&[p.len() as u8], p.as_bytes()].concat());
        parts.chain([0]).collect()
    };
    let record = |name: &str, kind: u8, seconds: u8, data: &[u8]| {
        [&wire(name)[..], &[0, kind, 0, 1, 0, 0, 0, seconds, 0, data.len() as u8], data].concat()
    };

    pc.send("net\r");
    pc.wait("names from 10.9.8.1 and 10.9.8.2 and 10.9.8.3");
    // The first says nothing, the second has a problem, and the third knows it.
    pc.send("host pawn.example\r");
    assert_eq!(question(&mut pc).0, 1);
    let (server, port, asked) = question(&mut pc);
    assert_eq!((server, &asked[12..]), (2, &[&wire("pawn.example")[..], &[0, 1, 0, 1]].concat()[..]));
    // Only the one who was asked may answer.
    answer(3, port, &names_answer(&asked, 0x8180, 1, &record("pawn.example", 1, 99, &[6, 6, 6, 6])));
    answer(2, port, &names_answer(&asked, 0x8182, 0, &[]));
    let (server, port, asked) = question(&mut pc);
    assert_eq!(server, 3);
    answer(3, port, &names_answer(&asked, 0x8180, 1, &record("pawn.example", 1, 99, &[1, 2, 3, 4])));
    pc.wait("1.2.3.4\npwny> ");

    // From now on the third is the first one to be asked. The first name is known, so nobody asks for it again.
    // Aliases, in the wrong order, and with other names in between.
    pc.send("host pawn.example\rhost www.rook.example\r");
    pc.wait("1.2.3.4\npwny> ");
    let (server, port, asked) = question(&mut pc);
    assert_eq!((server, &asked[12..]), (3, &[&wire("www.rook.example")[..], &[0, 1, 0, 1]].concat()[..]));
    let records = [
        record("a1.rook.example", 1, 99, &[5, 6, 7, 8]),
        record("other.example", 1, 99, &[6, 6, 6, 6]),
        record("H1.rook.example", 5, 99, &wire("a1.rook.example")),
        record("www.rook.EXAMPLE", 5, 2, &wire("h1.ROOK.example")),
    ];
    answer(3, port, &names_answer(&asked, 0x8180, 4, &records.concat()));
    pc.wait("5.6.7.8\npwny> ");
    pc.send("host\r");
    pc.wait("pawn.example 1.2.3.4, for ");
    pc.wait("www.rook.example 5.6.7.8, for ");

    // An alias alone: it asks for the other name. The first one is good for two seconds only, so then it asks again. The PC's clock may
    // be slower than ours, so the PC has to say when they are over.
    loop {
        let before = pc.got.len();
        pc.send("host\r");
        pc.wait("pawn.example 1.2.3.4, for ");
        pc.wait("pwny> ");
        if !pc.got[before..].contains("www.rook.example 5.6.7.8") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    pc.send("host www.rook.example\r");
    let (_, port, asked) = question(&mut pc);
    answer(3, port, &names_answer(&asked, 0x8180, 1, &record("www.rook.example", 5, 99, &wire("king.example"))));
    let (_, port, asked) = question(&mut pc);
    assert_eq!(asked[12..], [&wire("king.example")[..], &[0, 1, 0, 1]].concat());
    answer(3, port, &names_answer(&asked, 0x8180, 1, &record("king.example", 1, 99, &OUR_ADDRESS)));
    pc.wait("10.9.8.1\npwny> ");
    // One that leads to itself, whoever is asked.
    pc.send("host circle.example\r");
    for _ in 0..3 {
        let (server, port, asked) = question(&mut pc);
        answer(server, port, &names_answer(&asked, 0x8180, 1, &record("circle.example", 5, 99, &wire("circle.example"))));
    }
    pc.wait("its aliases lead nowhere\npwny> ");
    // One that doesn't exist.
    pc.send("host nobody.example\r");
    let (server, port, asked) = question(&mut pc);
    answer(server, port, &names_answer(&asked, 0x8183, 0, &[]));
    pc.wait("there is no address for this name\npwny> ");

    // Programs can ask, too.
    pc.send("start fetch queen.example 81 /\r");
    let (server, port, asked) = question(&mut pc);
    answer(server, port, &names_answer(&asked, 0x8180, 1, &record("queen.example", 1, 99, &OUR_ADDRESS)));
    let ask = Peer { net: &net, ports: (81, 0), place: 0, wanted: 0, room: 0 }.hear(&mut pc);
    Peer { net: &net, ports: (81, ask.port), place: 0, wanted: ask.place.wrapping_add(1), room: 0 }.send(RESET, &[]);
    pc.wait("the other side refuses it");
    // Nobody answers at all.
    pc.send("host silence.example\r");
    for _ in 0..6 {
        question(&mut pc);
    }
    pc.wait("nobody answers questions about names\npwny> ");
    assert!(!pc.got.contains("6.6.6.6"));
    pc.send("test\r");
    pc.wait("20000 times a piece taken or given back");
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
        let mut frame = match i % 5 {
            0 => packet(PC, PC_ADDRESS, 1, &icmp([&[8, 0, 0, 0][..], &data].concat())),
            1 => udp(PC, PC_ADDRESS, (53, 49152 + next(16384) as u16), &data),
            3 => Peer { net: &net, ports: (80, 50000), place: 1, wanted: 1, room: 9 }.segment(1, next(64) as u8, &[], &data),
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
    pc.wait("10.0.2.15 answers after ");
}

fn online<'a>(name: &str) -> (Net, Pc) {
    let image = build(name, OS);
    let net = Net::new(&image);
    let mut pc = Pc::start(&image, &[IMITATED, CABLE].concat());
    pc.wait("pwny> ");
    net.give_address(&mut pc);
    (net, pc)
}

/// TCP: what is lost, doubled, mixed up or wrong doesn't matter.
#[test]
fn connects_and_repeats() {
    let (net, mut pc) = online("net_tcp");

    // It asks for our card first, and the first message gets lost.
    pc.send("nc 10.9.8.1 80 hello world\\n\r");
    let ask = net.wait(&mut pc, |f| f[12..14] == [8, 6] && f[20..22] == [0, 1]);
    assert_eq!(ask[38..42], OUR_ADDRESS);
    net.send(&[&PC[..], &US, &[8, 6, 0, 1, 8, 0, 6, 4, 0, 2], &US, &OUR_ADDRESS, &PC, &PC_ADDRESS, &[0; 18]].concat());
    let nobody = Peer { net: &net, ports: (80, 0), place: 0, wanted: 0, room: 0 };
    let lost = nobody.hear(&mut pc);
    assert_eq!((lost.says, &lost.options[..]), (START, &[2, 4, 5, 0xb4, 1, 3, 3, 4, 1, 1, 4, 2][..]));
    // A wrong answer to it is refused. So is one that ends it without knowing our place.
    let mut wrong = Peer { net: &net, ports: (80, lost.port), place: 7, wanted: lost.place, room: 9 };
    wrong.send(START, &[]);
    let refused = wrong.hear(&mut pc);
    assert_eq!((refused.says, refused.place), (RESET, lost.place));
    wrong.send(RESET, &[]);
    // Our places are about to start again at 0.
    let mut peer = Peer::accept(&net, &mut pc, 80, 0xffff_fff0);
    assert_eq!(peer.wanted, lost.place.wrapping_add(1), "it began at another place");

    // The words, and again because nobody answered.
    for _ in 0..2 {
        let heard = peer.hear(&mut pc);
        assert_eq!((heard.place, &heard.data[..]), (peer.wanted, &b"hello world\n\n"[..]));
    }
    peer.wanted = peer.wanted.wrapping_add(13);

    // The third part first, then the second, the fourth with some of the third, and the first two twice.
    let text = b"one two three four five six seven\n";
    let at = |i: usize| peer.place.wrapping_add(i as u32);
    for (from, end) in [(8, 14), (4, 8), (12, 19), (24, 34)] {
        peer.send_at(at(from), ANSWER, &text[from..end]);
        assert_eq!(peer.hear(&mut pc).answer, peer.place);
    }
    for _ in 0..2 {
        peer.send_at(at(0), ANSWER, &text[..4]);
        assert_eq!(peer.hear(&mut pc).answer, at(19));
    }
    // Nonsense: far away, for something it never sent, and from somebody who guesses.
    peer.send_at(at(0x100000), ANSWER, b"far");
    assert_eq!(peer.hear(&mut pc).answer, at(19));
    peer.wanted = peer.wanted.wrapping_add(1000);
    peer.send_at(at(19), ANSWER, b"never");
    peer.wanted = peer.wanted.wrapping_sub(1000);
    assert_eq!(peer.hear(&mut pc).answer, at(19));
    peer.send_at(at(20), RESET, &[]);
    assert_eq!(peer.hear(&mut pc).answer, at(19));
    peer.send_at(at(19), START, &[]);
    assert_eq!(peer.hear(&mut pc).answer, at(19));
    peer.send_at(at(0), ANSWER, &text[..34]);
    peer.place = at(34);
    peer.hear_answer(&mut pc);
    pc.wait("one two three four five six seven\n");

    // The end comes before the last words.
    let place = peer.place;
    peer.send_at(place.wrapping_add(5), ANSWER | END, &[]);
    peer.send(0, b"done\n");
    peer.place = peer.place.wrapping_add(1);
    pc.wait("done\npwny> ");
    let end = loop {
        let heard = peer.hear_answer(&mut pc);
        if heard.says & END != 0 {
            break heard;
        }
    };
    assert_eq!(end.place, peer.wanted);
    // Its end is repeated until we answer, and after that there is no such connection.
    assert_eq!(peer.hear_answer(&mut pc).says & END, END);
    peer.wanted = peer.wanted.wrapping_add(1);
    peer.send(0, &[]);
    peer.send(0, b"anybody there?");
    let gone = peer.hear(&mut pc);
    assert_eq!((gone.says, gone.place), (RESET, peer.wanted));
}

/// Many gaps, a line that loses something, and how much is on its way at once.
#[test]
fn fills_gaps_and_slows_down() {
    let (net, mut pc) = online("net_gaps");
    net.ask_for_pc(&mut pc);
    let options = &[2, 4, 0, 64, 1, 3, 3, 0, 1, 1, 4, 2][..];
    let answer_to = |pc: &mut Pc, port: u16| {
        let mut peer = Peer { net: &net, ports: (port, 0), place: 0, wanted: 0, room: 60000 };
        let ask = peer.hear(pc);
        (peer.ports.1, peer.wanted, peer.place) = (ask.port, ask.place.wrapping_add(1), 1);
        net.send(&peer.segment(0, START | ANSWER, options, &[]));
        peer
    };

    // Every second letter is missing, more often than there is room to remember. It says which parts it has, the newest first.
    pc.send("nc 10.9.8.1 90 gaps\r");
    let mut peer = answer_to(&mut pc, 90);
    while peer.hear(&mut pc).data != b"gaps\n" {}
    peer.wanted = peer.wanted.wrapping_add(5);
    peer.send(0, &[]);
    let text: Vec<u8> = (0..300).map(|i| b'a' + (i % 26) as u8).collect();
    for i in 0..150 {
        peer.send_at(2 + 2 * i, ANSWER, &text[2 * i as usize + 1..][..1]);
        let heard = loop {
            let heard = peer.hear(&mut pc);
            if heard.data.is_empty() {
                break heard;
            }
        };
        let newest = 2 + 2 * i.min(127);
        assert_eq!((heard.answer, heard.options[3]), (1, 2 + 8 * (i as u8 + 1).min(4)));
        assert_eq!(heard.options[4..12], [newest.to_be_bytes(), (newest + 1).to_be_bytes()].concat());
    }
    peer.send_at(1, ANSWER | END, &text);
    pc.wait(std::str::from_utf8(&text).unwrap());

    // 570 letters are 9 messages, since we only take 64 at a time. We say that all but the first and the fourth have arrived.
    let words = "x".repeat(550);
    pc.send(&format!("nc 10.9.8.1 91 {words}\r"));
    let mut peer = answer_to(&mut pc, 91);
    let first: Vec<_> = std::iter::from_fn(|| Some(peer.hear(&mut pc))).filter(|s| !s.data.is_empty()).take(9).collect();
    assert_eq!((first[0].data.len(), first[8].data.len()), (64, 551 - 8 * 64));
    let at = |i: usize| first[i].place.to_be_bytes();
    let start = std::time::Instant::now();
    let options = [&[1, 1, 5, 18][..], &at(4), &at(8), &at(1), &at(3)].concat();
    net.send(&peer.segment(1, ANSWER, &options, &[]));
    let again: Vec<_> = std::iter::from_fn(|| Some(peer.hear(&mut pc))).filter(|s| !s.data.is_empty()).take(2).collect();
    assert_eq!((again[0].place, again[1].place), (first[0].place, first[3].place));
    println!("both again after {:?}", start.elapsed());
    peer.wanted = peer.wanted.wrapping_add(551);
    peer.send(END, b"thanks\n");
    pc.wait("thanks\npwny> ");
}

/// Packets in several parts, in both directions.
#[test]
fn puts_parts_together() {
    let (net, mut pc) = online("net_parts");
    net.ask_for_pc(&mut pc);
    let ping = |turn: u8, length: usize| {
        let data = (0..length).map(|i| if i == 0 { 8 } else if i == 7 { turn } else if i < 8 { 0 } else { (i * 7 >> 3) as u8 });
        icmp(data.collect())
    };
    // A part of `data`, with the bytes from `from` to `end`.
    let part = |number: u8, data: &[u8], from: usize, end: usize| {
        let mut frame = packet(PC, PC_ADDRESS, 1, &data[from..end]);
        frame[19] = number;
        let place = (from / 8) as u16 | if end < data.len() { 0x2000 } else { 0 };
        frame[20..22].copy_from_slice(&place.to_be_bytes());
        frame[24..26].fill(0);
        let sum = checksum(&frame[14..34]).to_be_bytes();
        frame[24..26].copy_from_slice(&sum);
        frame
    };
    // Reads an answer, which can come in parts too.
    let mut answer = |turn: u8, length: usize| {
        let mut data = vec![0; length];
        let mut got = 0;
        while got < length {
            let frame = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 1);
            assert_eq!(checksum(&frame[14..34]), 0);
            let bytes = u16::from_be_bytes([frame[16], frame[17]]) as usize - 20;
            let flags = u16::from_be_bytes([frame[20], frame[21]]);
            let from = usize::from(flags & 0x1fff) * 8;
            assert_eq!(flags & 0x2000 != 0, from + bytes < length);
            data[from..from + bytes].copy_from_slice(&frame[34..34 + bytes]);
            got += bytes;
        }
        assert_eq!((got, checksum(&data), data[0]), (length, 0, 0));
        assert_eq!(data[4..], ping(turn, length)[4..]);
    };

    // In order, in the wrong order, and doubled. The largest packet that there can be has 45 parts.
    for (turn, length) in [(1, 1481), (2, 3000), (3, 4001), (4, 65515)] {
        let data = ping(turn, length);
        let mut parts: Vec<_> = (0..length).step_by(1480).map(|from| part(turn, &data, from, length.min(from + 1480))).collect();
        if turn > 1 {
            parts.reverse();
            parts.insert(1, parts[0].clone());
        }
        parts.iter().for_each(|p| net.send(p));
        answer(turn, length);
    }
    // Two packets whose parts come alternately.
    let (a, b) = (ping(5, 2000), ping(6, 2000));
    for (number, data, from, end) in [(5, &a, 0, 800), (6, &b, 0, 800), (5, &a, 800, 2000), (6, &b, 800, 2000)] {
        net.send(&part(number, data, from, end));
    }
    answer(5, 2000);
    answer(6, 2000);
    // Parts that overlap, end twice, go on after the end or are too long. None of these gets an answer.
    let long = ping(7, 4000);
    let mut beyond = part(12, &long, 3200, 4000);
    beyond[20..22].copy_from_slice(&0x1fffu16.to_be_bytes());
    beyond[24..26].fill(0);
    let sum = checksum(&beyond[14..34]).to_be_bytes();
    beyond[24..26].copy_from_slice(&sum);
    for frame in [
        part(8, &long, 0, 1600 - 800),
        part(8, &long, 400, 1600),
        part(9, &long, 1600, 2400),
        part(9, &long[..800], 0, 800),
        part(10, &long[..1600], 800, 1600),
        part(10, &long[..2400], 1600, 2400),
        beyond,
    ] {
        net.send(&frame);
    }
    // More beginnings than there is room for. The next whole packet still works.
    (20..60).for_each(|number| net.send(&part(number, &long, 0, 1200)));
    let last = ping(8, 2500);
    net.send(&part(70, &last, 1200, 2500));
    net.send(&part(70, &last, 0, 1200));
    answer(8, 2500);
    // What never became whole is forgotten after a while, and its memory comes back.
    std::thread::sleep(std::time::Duration::from_secs(16));
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// What a router says about a packet of the PC: it sends the beginning back.
fn complaint(kind: u8, code: u8, room: u16, about: &[u8]) -> Vec<u8> {
    let [high, low] = room.to_be_bytes();
    packet(PC, PC_ADDRESS, 1, &icmp([&[kind, code, 0, 0, 0, 0, high, low], &about[14..42]].concat()))
}

#[test]
fn hears_complaints() {
    let (net, mut pc) = online("net_complaints");
    net.ask_for_pc(&mut pc);
    let is_ping = |f: &[u8]| f[12..14] == [8, 0] && f[23] == 1 && f[34] == 8;

    // Each ping gets another one. A complaint about something else doesn't count.
    pc.send("ping 1.2.3.4\r");
    for (kind, code, says) in [
        (3, 0, "10.9.8.1 says: there is no way to that network"),
        (3, 1, "10.9.8.1 says: that computer can't be reached"),
        (11, 0, "10.9.8.1 says: it was on its way for too long"),
        (3, 13, "10.9.8.1 says: it isn't allowed there"),
    ] {
        let ask = net.wait(&mut pc, is_ping);
        for at in [29, 33, 38, 41] {
            let mut other = ask.clone();
            other[at] ^= 1;
            net.send(&complaint(3, 3, 0, &other));
        }
        net.send(&complaint(kind, code, 0, &ask));
        pc.wait(says);
    }
    pc.wait("4 sent, 0 answered, 4 lost\npwny> ");

    // Nobody knows names here.
    pc.send("host knight.example.com\r");
    let ask = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 17 && f[36..38] == [0, 53]);
    net.send(&complaint(3, 3, 0, &ask));
    pc.wait("10.9.8.1 says: nobody listens at that port\npwny> ");

    // Connecting. Somebody who only guesses doesn't know the place.
    pc.send("nc 10.9.8.1 90 words\r");
    let ask = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 6);
    let mut other = ask.clone();
    other[41] ^= 4;
    net.send(&complaint(3, 0, 0, &other));
    net.send(&complaint(3, 1, 0, &ask));
    pc.wait("that computer can't be reached\npwny> ");

    // Too large for the way: the same bytes come in smaller messages. Everything else doesn't disturb an open connection.
    let words = "y".repeat(560);
    pc.send(&format!("nc 10.9.8.1 91 {words}\r"));
    let mut peer = Peer::accept(&net, &mut pc, 91, 1000);
    let large = net.wait(&mut pc, |f| f.len() > 600 && f[23] == 6);
    assert_eq!(large[20..22], [0x40, 0], "routers may not divide it");
    net.send(&complaint(3, 1, 0, &large));
    net.send(&complaint(3, 4, 0, &large));
    let first = peer.hear(&mut pc);
    let second = peer.hear(&mut pc);
    assert_eq!((first.place, first.data.len()), (peer.wanted, 536));
    assert_eq!((second.place, second.data.len()), (peer.wanted.wrapping_add(536), 25));
    peer.wanted = peer.wanted.wrapping_add(561);
    peer.send(END, b"small enough\n");
    pc.wait("small enough\npwny> ");

    // It complains too, but not about everything at once.
    let ours = udp(PC, PC_ADDRESS, (5000, 6000), b"anybody there?");
    (0..20).for_each(|_| net.send(&ours));
    let heard = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 1);
    assert_eq!((&heard[34..36], checksum(&heard[34..70])), (&[3, 3][..], 0));
    assert_eq!(heard[42..70], ours[14..42]);
    let more = std::iter::from_fn(|| net.receive()).filter(|f| f[12..14] == [8, 0] && f[23] == 1).count();
    assert!(more < 3, "{more} more complaints");
}

/// What can go wrong with a connection, and what the user hears about it.
#[test]
fn says_why_a_connection_ended() {
    let (net, mut pc) = online("net_ends");
    net.ask_for_pc(&mut pc);

    pc.send("nc 10.9.8.1 81\r");
    let nobody = Peer { net: &net, ports: (81, 0), place: 0, wanted: 0, room: 0 };
    let ask = nobody.hear(&mut pc);
    Peer { net: &net, ports: (81, ask.port), place: 0, wanted: ask.place.wrapping_add(1), room: 0 }.send(RESET, &[]);
    pc.wait("the other side refuses it\npwny> ");

    pc.send("nc 10.9.8.1 82 words\r");
    let mut peer = Peer::accept(&net, &mut pc, 82, 1000);
    peer.send(0, b"half a li");
    pc.wait("half a li");
    peer.send(RESET, &[]);
    pc.wait("\nthe other side has ended it\npwny> ");

    // Without room, it asks with one byte from time to time. Then there is room for 5, and then for all.
    pc.send("nc 10.9.8.1 83 0123456789\r");
    let mut peer = Peer { net: &net, ports: (83, 0), place: 5000, wanted: 0, room: 0 };
    let ask = peer.hear(&mut pc);
    (peer.ports.1, peer.wanted) = (ask.port, ask.place.wrapping_add(1));
    peer.send_at(4999, START | ANSWER, &[]);
    assert_eq!(peer.hear(&mut pc).data, b"");
    for _ in 0..3 {
        while peer.hear(&mut pc).data != b"0" {}
        peer.send(0, &[]);
    }
    let mut all = Vec::new();
    peer.room = 5;
    while all.len() < 11 {
        peer.send(0, &[]);
        let heard = peer.hear(&mut pc);
        assert_eq!(heard.place, peer.wanted);
        assert!(heard.data.len() <= 5);
        peer.wanted = peer.wanted.wrapping_add(heard.data.len() as u32);
        all.extend(heard.data);
    }
    assert_eq!(all, b"0123456789\n");
    // Escape ends it from this side. Then nobody reads what we send.
    peer.send(0, &[]);
    pc.send("\x1b");
    pc.wait("stopped\npwny> ");
    assert_eq!(peer.hear(&mut pc).says, END | ANSWER | 8);
    peer.send(0, b"still here");
    assert_eq!(peer.hear(&mut pc).says & RESET, RESET);

    // Both ask at the same time.
    pc.send("nc 10.9.8.1 84 both\r");
    let mut peer = Peer { net: &net, ports: (84, 0), place: 77, wanted: 0, room: 60000 };
    let ask = peer.hear(&mut pc);
    peer.ports.1 = ask.port;
    peer.send_at(77, START, &[]);
    peer.place = 78;
    assert_eq!(peer.hear(&mut pc).says, START | ANSWER);
    peer.wanted = ask.place.wrapping_add(1);
    peer.send_at(77, START | ANSWER, &[]);
    while peer.hear_answer(&mut pc).data != b"both\n" {}
    peer.wanted = peer.wanted.wrapping_add(5);
    peer.send(END, b"yes\n");
    pc.wait("yes\npwny> ");

    for (line, says) in [
        ("nc 10.9.8.1 0", "0 isn't a port"),
        ("nc 10.9.8.1 65536", "65536 isn't a port"),
        ("nc 10.9.8.1", "nc HOST PORT WORDS"),
        ("nc 10.9.8.200 80", "nobody here knows the way there"),
    ] {
        pc.send(&format!("{line}\r"));
        pc.wait(says);
    }
}

/// Others call the PC: one after the other, many at once, and a flood of callers who never go on.
#[test]
fn answers_callers() {
    let (net, mut pc) = online("net_listens");
    net.ask_for_pc(&mut pc);
    let caller = |from: u16, port: u16| Peer { net: &net, ports: (from, port), place: 5000, wanted: 0, room: 60000 };
    // The caller's first message, and the PC's answer to it.
    let call = |pc: &mut Pc, from: u16, port: u16| {
        let mut peer = caller(from, port);
        net.send(&peer.segment(4999, START, &[2, 4, 5, 0xb4, 1, 3, 3, 2, 1, 1, 4, 2], &[]));
        let answer = peer.hear(pc);
        assert_eq!((answer.says, answer.answer), (START | ANSWER, 5000));
        peer.wanted = answer.place.wrapping_add(1);
        (peer, answer)
    };
    let all_skills = [2, 4, 5, 0xb4, 1, 3, 3, 4, 1, 1, 4, 2];

    // Nobody listens yet.
    net.send(&caller(5000, 80).segment(4999, START, &[], &[]));
    assert_eq!(caller(5000, 80).hear(&mut pc).says, RESET | ANSWER);

    pc.send("nc --listen 80 good \\n morning\r");
    pc.wait("10.9.8.77 listens at port 80. Escape ends it\n");
    let (mut peer, first) = call(&mut pc, 5000, 80);
    assert_eq!(first.options, all_skills);
    // The answer was lost, so the same again. Then by itself, after a second.
    assert_eq!(call(&mut pc, 5000, 80).1.place, first.place);
    assert_eq!(peer.hear(&mut pc).place, first.place);
    // Whoever says yes has to know the place.
    let mut wrong = caller(5000, 80);
    wrong.wanted = peer.wanted.wrapping_add(1);
    wrong.send(0, &[]);
    assert_eq!(wrong.hear(&mut pc).says, RESET);
    // The second half of the first line comes first.
    peer.send_at(5006, ANSWER | END, b"world\n");
    peer.send_at(5000, ANSWER, b"hello ");
    pc.wait("10.9.8.1:5000 calls\n10.9.8.1:5000 says: hello world\n");
    let mut heard = Vec::new();
    while !heard.ends_with(b"morning\n") {
        heard.extend(peer.hear(&mut pc).data);
    }
    assert_eq!(heard, b"good \n morning\n");
    peer.wanted = peer.wanted.wrapping_add(heard.len() as u32 + 1);
    peer.place = 5013;
    peer.send(0, &[]);
    pc.wait("10.9.8.1:5000 is done\n");
    // From the same port again, while the old connection still rests.
    let mut again = caller(5000, 80);
    again.place = 9000;
    net.send(&again.segment(8999, START, &[], &[]));
    let answer = again.hear(&mut pc);
    assert_eq!((answer.says, answer.answer), (START | ANSWER, 9000));
    assert_eq!(answer.options, [2, 4, 5, 0xb4]);
    net.send(&again.segment(9000, RESET, &[], &[]));
    pc.send("\x1b");
    pc.wait("stopped\npwny> ");

    // A flood. The first 8 are remembered. All others get a cookie, and nothing is remembered about them.
    pc.send("nc --listen 81\r");
    pc.wait("Escape ends it\n");
    let mut calls: Vec<_> = (0..200).map(|i| call(&mut pc, 6000 + i, 81)).collect();
    assert_eq!(calls.iter().filter(|c| c.1.options == all_skills).count(), 8);
    assert!(calls[8..].iter().all(|c| c.1.options == [2, 4, 5, 0xb4]));
    // Still, whoever is real comes in. A cookie of somebody else doesn't help.
    let mut thief = caller(7000, 81);
    thief.wanted = calls[100].0.wanted;
    thief.send(0, b"let me in");
    assert_eq!(thief.hear(&mut pc).says, RESET);
    for i in 100..116 {
        calls[i].0.send(0, &[]);
        pc.wait(&format!("10.9.8.1:{} calls", 6000 + i));
    }
    // 16 from one address are enough. The next one has to wait until one of them leaves.
    let late = calls.pop().unwrap().0;
    late.send_at(5000, ANSWER, b"me too\n");
    calls[100].0.send(0, b"still here\n");
    pc.wait("10.9.8.1:6100 says: still here\n");
    calls[100].0.send(RESET, &[]);
    pc.wait("10.9.8.1:6100: the other side has ended it\n");
    // Its place is only free a moment after that text. So we repeat it, as any caller does.
    for _ in 0..5 {
        late.send_at(5000, ANSWER, b"me too\n");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    pc.wait("10.9.8.1:6199 calls\n10.9.8.1:6199 says: me too\n");
    assert!(!pc.got.contains(":7000"));
    pc.send("\x1b");
    pc.wait("stopped\npwny> ");
    // Nothing is left of any of them.
    late.send_at(5007, ANSWER, b"hello?");
    loop {
        let heard = late.hear(&mut pc);
        if heard.says & RESET != 0 {
            break;
        }
    }
    pc.send("test\r");
    pc.wait("taken and given back");
    pc.send("nc --listen 81\r");
    pc.wait("listens at port 81");
}

/// Programs with connections: a web server for Linux and for PwnSlopSy itself, and one that gets pages.
#[test]
fn programs_use_connections() {
    use std::io::{Read, Write};
    // A port that is free now.
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let nic = format!("user,model=e1000,hostfwd=tcp:{door}-:80");
    let image = build("net_programs", OS);
    let mut pc = Pc::start(&image, &[IMITATED, &["-nic", &nic]].concat());
    pc.wait("pwny> ");
    pc.send("start web 80\r");
    pc.wait("a page is at port 80\n");
    pc.send("ping 10.0.2.2\r");
    pc.wait("10.0.2.2 answers after");
    let ask = move |path: &str| {
        let mut line = std::net::TcpStream::connect(door).unwrap();
        line.set_read_timeout(Some(std::time::Duration::from_secs(25))).unwrap();
        write!(line, "GET {path} HTTP/1.0\r\n\r\n").unwrap();
        let mut all = Vec::new();
        line.read_to_end(&mut all).unwrap();
        let end = all.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        (String::from_utf8(all[..end].to_vec()).unwrap(), all[end + 4..].to_vec())
    };
    // Some who say nothing at all, and three who want a lot at the same time.
    let _silent: Vec<_> = (0..5).map(|_| std::net::TcpStream::connect(door).unwrap()).collect();
    let bytes = |count: usize| -> Vec<u8> { (0..count).map(|i| (i * 167 ^ i >> 8) as u8).collect() };
    let runs: Vec<_> = (1..=3).map(|i| std::thread::spawn(move || ask(&format!("/bytes/{}", i * 300_000)))).collect();
    // The shell goes on meanwhile, and so do other programs.
    pc.send("start queens\r");
    pc.wait("eight queens can stand in 92 ways");
    for (i, run) in runs.into_iter().enumerate() {
        let (header, got) = run.join().unwrap();
        assert!(header.starts_with("HTTP/1.0 200 OK\r\n") && header.ends_with(&format!("Content-Length: {}", got.len())), "{header}");
        assert!(got == bytes((i + 1) * 300_000), "a wrong byte");
    }
    assert!(String::from_utf8(ask("/").1).unwrap().contains("Hello from a chess board"));
    assert!(ask("/nothing").0.contains("404"));

    // It asks itself, then Linux, then a port where nobody is.
    let sum = |data: &[u8]| {
        let file = image.with_file_name("sum");
        std::fs::write(&file, data).unwrap();
        let sum = std::process::Command::new("sha256sum").arg(&file).output().unwrap();
        String::from_utf8_lossy(&sum.stdout[..64]).into_owned()
    };
    pc.send("start fetch 10.0.2.15 80 /bytes/200000\r");
    pc.wait("200000 bytes in ");
    pc.wait(&sum(&bytes(200_000)));
    let body = "a page from Linux\n".repeat(20_000);
    let port = serve(body.clone());
    pc.send(&format!("start fetch 10.0.2.2 {port} /page\r"));
    pc.wait(&format!("{} bytes in ", body.len()));
    pc.wait(&sum(body.as_bytes()));
    pc.send("start fetch 10.0.2.15 81 /\r");
    pc.wait("the other side refuses it");
    // One server for each port. When it's captured, its port and its connections are gone.
    pc.send("start web 80\r");
    pc.wait("somebody listens at that port already");
    pc.send("capture a1\rstart fetch 10.0.2.15 80 /\r");
    pc.wait("the other side refuses it");
    pc.send("test\r");
    pc.wait("20000 times a piece taken or given back");
}

/// Linux as the other side, through QEMU's own network.
#[test]
fn downloads_from_linux() {
    let options = [IMITATED, &["-nic", "user,model=e1000"]].concat();
    let image = build("net_download", OS);
    let body: String = (0..150_000).map(|i| format!("{:07}\n", i * 7919 % 10_000_000)).collect();
    let answer = format!("HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    let file = image.with_file_name("answer");
    std::fs::write(&file, &answer).unwrap();
    let sum = std::process::Command::new("sha256sum").arg(&file).output().unwrap();
    let port = serve(body);
    let mut pc = Pc::start(&image, &options);
    pc.wait("pwny> ");
    pc.send(&format!("nc --hash 10.0.2.2 {port} GET / HTTP/1.0\\r\\n\\r\r"));
    pc.wait(&format!("{} bytes in ", answer.len()));
    pc.wait(&String::from_utf8_lossy(&sum.stdout[..64]));
    // Nothing is left of it.
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// A web server that sends exactly these bytes for a path, slowly if there are several parts, and then hangs up. Its address in the
/// answers is `HERE`. Gives back its port, and the questions it heard.
fn serve_answers(answers: Vec<(&'static str, Vec<Vec<u8>>)>) -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = server.local_addr().unwrap().port();
    let questions = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let heard = questions.clone();
    std::thread::spawn(move || {
        for client in server.incoming() {
            let mut client = client.unwrap();
            let (mut asked, mut bytes) = (Vec::new(), [0; 1024]);
            while !asked.ends_with(b"\r\n\r\n") {
                match client.read(&mut bytes) {
                    Ok(count) if count > 0 => asked.extend(&bytes[..count]),
                    _ => break,
                }
            }
            // A form comes behind the header.
            let head = String::from_utf8_lossy(&asked).to_string();
            let body = head.split("Content-Length: ").nth(1).map_or(0, |b| b.split("\r\n").next().unwrap().parse::<usize>().unwrap());
            while asked.len() < head.len() + body {
                match client.read(&mut bytes) {
                    Ok(count) if count > 0 => asked.extend(&bytes[..count]),
                    _ => break,
                }
            }
            let asked = String::from_utf8(asked).unwrap();
            let path = asked.split(' ').nth(1).unwrap_or("").to_string();
            heard.lock().unwrap().push(asked);
            // `/page 304` is for those who only want to know whether it has changed.
            let same = format!("{path} 304");
            let knows = asked_again(heard.lock().unwrap().last().unwrap());
            let parts = answers.iter().find(|(p, _)| knows && *p == same).or(answers.iter().find(|(p, _)| *p == path)).map(|(_, parts)| parts.clone());
            for part in parts.unwrap_or(vec![b"HTTP/1.1 404 Not Found\r\nContent-Length: 8\r\n\r\nno page\n".to_vec()]) {
                // `PORT_` in a page is this server's, which always has 5 digits here.
                let part = String::from_utf8(part).map_or_else(|e| e.into_bytes(), |text| text.replace("PORT_", &port.to_string()).into_bytes());
                if client.write_all(&part).is_err() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
        }
    });
    (port, questions)
}

fn asked_again(question: &str) -> bool {
    question.contains("\r\nIf-None-Match: ") || question.contains("\r\nIf-Modified-Since: ")
}

/// Packed by Python, which has zlib.
fn gzip(data: &[u8]) -> Vec<u8> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let code = "import gzip, sys; sys.stdout.buffer.write(gzip.compress(sys.stdin.buffer.read()))";
    let mut child = Command::new("python3").args(["-c", code]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    child.wait_with_output().unwrap().stdout
}

/// `get` shows pages and saves them: packed, with a length, in chunks, after being sent elsewhere, and never half of one.
#[test]
fn gets_pages() {
    let image = build("net_get", OS);
    let dir = image.parent().unwrap();
    let disk = dir.join("files.img");
    let disk = disk.to_str().unwrap();
    files_tool(&["make", disk, "8"]);

    let large: Vec<u8> = (0..1_000_000u32).map(|i| (i * 167 ^ i >> 8) as u8).collect();
    let mut chunks = vec![b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec()];
    for part in large.chunks(70_001) {
        chunks.push([format!("{:x};x=y\r\n", part.len()).as_bytes(), part, b"\r\n"].concat());
    }
    chunks.push(b"0\r\nLast: line\r\n\r\n".to_vec());
    let moved = |to: &str| vec![format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 6\r\n\r\nmoved\n").into_bytes()];
    // Texts that get smaller, much smaller, and pages that are packed in a wrong way
    let text: Vec<u8> = (0..60_000u32).flat_map(|i| format!("move {} is {}\n", i, i * 7919 % 1000).into_bytes()).collect();
    let packed_text = gzip(&text);
    let says_packed = |how: &str, page: &[u8]| {
        vec![[format!("HTTP/1.1 200 OK\r\nContent-Encoding: {how}\r\nContent-Length: {}\r\n\r\n", page.len()).as_bytes(), page].concat()]
    };
    let mut packed_chunks = vec![b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec()];
    for part in packed_text.chunks(9_999) {
        packed_chunks.push([format!("{:x}\r\n", part.len()).as_bytes(), part, b"\r\n"].concat());
    }
    packed_chunks.push(b"0\r\n\r\n".to_vec());
    let small = gzip(b"a packed page");
    let mut wrong = small.clone();
    *wrong.last_mut().unwrap() ^= 1;
    let without_end = [b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\n\r\n", &packed_text[..packed_text.len() / 2]].concat();
    let (port, questions) = serve_answers(vec![
        ("/packed", says_packed("gzip", &small)),
        ("/text", packed_chunks),
        ("/nothing-packed", says_packed("gzip", b"")),
        ("/wrong", says_packed("gzip", &wrong)),
        ("/cut", vec![without_end]),
        ("/lie", says_packed("gzip", b"<p>this is not packed at all</p>")),
        ("/brotli", says_packed("br", b"who knows")),
        ("/bomb", says_packed("gzip", &gzip(&vec![b'a'; 100_000_000]))),
        ("/game.tar.gz?x=1", says_packed("x-gzip", &small)),
        ("/", vec![b"HTTP/1.1 200 OK\r\nContent-Length: 14\r\n\r\nthe first page".to_vec()]),
        ("/large", chunks),
        ("/a/moved", moved("../b/./next?x=1#place")),
        ("/b/next?x=1", moved("/large")),
        ("/circle", moved("/circle")),
        ("/secret", moved("https://localhost:1/x")),
        ("/half", vec![b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nonly this".to_vec()]),
        ("/huge", vec![b"HTTP/1.1 200 OK\r\nContent-Length: 90000000\r\n\r\nx".to_vec()]),
        ("/empty", vec![b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".to_vec()]),
        ("/other", vec![b"SSH-2.0-chess\r\n".to_vec()]),
    ]);
    let here = format!("http://10.0.2.2:{port}");
    let drive = format!("format=raw,index=2,file={disk}");
    let mut pc = Pc::start(&image, &[IMITATED, &["-nic", "user,model=e1000", "-drive", &drive]].concat());
    pc.wait("pwny> ");
    let mut get = |what: &str, answers: &[&str]| {
        pc.send(&format!("get {what}\r"));
        for answer in answers {
            pc.wait(answer);
        }
        pc.wait("pwny> ");
    };
    get(&format!("10.0.2.2:{port}"), &["the first page\n"]);
    get(&format!("{here}/nothing"), &["the server says 404 Not Found\nno page\n"]);
    get(&format!("{here}/a/moved /"), &[
        &format!("it goes on at {here}/b/next?x=1\nit goes on at {here}/large\n"),
        "/moved: 1000000 bytes in ",
    ]);
    get(&format!("{here} /"), &["/index.html: 14 bytes in "]);
    get(&format!("{here}/empty nothing"), &["/nothing: 0 bytes in "]);
    // None of these may change the file that is there.
    get(&format!("{here}/half index.html"), &["the answer ended too early\n"]);
    get(&format!("{here}/huge index.html"), &["there isn't enough room on the disk\n"]);
    get(&format!("{here}/missing index.html"), &["the server says 404 Not Found\n"]);
    get(&format!("{here}/circle index.html"), &["the servers send us around in circles\n"]);
    get(&format!("{here}/secret index.html"), &["it goes on at https://localhost:1/x\nthe other side refuses it\n"]);
    get(&format!("{here}/other index.html"), &["this isn't an answer of a web server\n"]);
    get(&format!("{here}/ no/folder"), &["no/folder: "]);
    get(&format!("{here}/packed"), &["a packed page\n"]);
    get(&format!("{here}/text text"), &[&format!("/text: {} bytes in ", text.len()), &format!(" ms, packed {}\n", packed_text.len())]);
    get(&format!("{here}/nothing-packed nothing"), &["/nothing: 0 bytes in "]);
    get(&format!("{here}/game.tar.gz?x=1 /"), &[&format!("/game.tar.gz: {} bytes in ", small.len())]);
    get(&format!("{here}/wrong"), &["a packed page\nthe packed data is damaged\n"]);
    get(&format!("{here}/wrong index.html"), &["the packed data is damaged\n"]);
    get(&format!("{here}/cut index.html"), &["the packed data ended too early\n"]);
    get(&format!("{here}/lie index.html"), &["this isn't packed with gzip\n"]);
    get(&format!("{here}/brotli"), &["the page is packed in an unknown way\n"]);
    get(&format!("{here}/brotli index.html"), &["index.html: the page is packed in an unknown way\n"]);
    // 100 KB that become more than the disk has
    get(&format!("{here}/bomb index.html"), &["the disk is full\n"]);
    get("ftp://10.0.2.2/", &["only addresses with http:// and https:// work\n"]);
    get("", &["it goes like this: get URL"]);
    // Nothing is left of all that.
    pc.send("test\r");
    pc.wait("taken and given back");
    drop(pc);

    let first = questions.lock().unwrap()[0].clone();
    assert!(first.starts_with(&format!("GET / HTTP/1.1\r\nHost: 10.0.2.2:{port}\r\n")), "{first}");
    assert!(first.contains("\r\nAccept-Encoding: gzip\r\n"), "{first}");
    let file = questions.lock().unwrap().iter().find(|q| q.starts_with("GET /game.tar.gz")).unwrap().clone();
    assert!(file.contains("\r\nAccept-Encoding: identity\r\n"), "{file}");
    assert_eq!(questions.lock().unwrap().iter().filter(|q| q.starts_with("GET /circle ")).count(), 11);
    let check = files_tool(&["check", disk]);
    assert!(check.starts_with("no mistakes: 5 files and folders"), "{check}");
    let got = |name: &str| {
        let to = dir.join("got");
        let _ = std::fs::remove_file(&to);
        files_tool(&["get", disk, name, to.to_str().unwrap()]);
        std::fs::read(to).unwrap()
    };
    assert!(got("/moved") == large, "a wrong byte");
    assert_eq!(got("/index.html"), b"the first page");
    assert!(got("/text") == text, "a wrong byte in a packed page");
    assert_eq!(got("/game.tar.gz"), small);
    assert_eq!(got("/nothing"), b"");
}

/// PwnSlopSy with one more authority to trust, and servers with certificates from there. Gives back its image, the servers and their ports.
fn with_authority(name: &str) -> (std::path::PathBuf, std::process::Child, Vec<u16>) {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    let parts = [include_str!("crypto/openssl.py"), include_str!("crypto/authority.py"), include_str!("crypto/server.py")];
    let mut servers = Command::new("python3").args(["-c", &parts.concat()]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut says = String::new();
    BufReader::new(servers.stdout.as_mut().unwrap()).read_line(&mut says).unwrap();
    let mut words = says.split_whitespace();
    let root = words.next().expect("the servers don't start");
    let ports = words.map(|word| word.parse().unwrap()).collect();

    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let copy = Command::new("cp").arg("-r").arg(concat!(env!("CARGO_MANIFEST_DIR"), "/os")).arg(&dir).status().unwrap();
    assert!(copy.success());
    let file = dir.join("pwnslopsy.pwny");
    let bytes: Vec<String> = (0..root.len()).step_by(2).map(|i| format!("0x{}", &root[i..i + 2])).collect();
    let source = std::fs::read_to_string(&file).unwrap();
    let changed = source
        .replace("opening {", &format!("black pawn[{}] test_root = [{}];\n\nopening {{", bytes.len(), bytes.join(", ")))
        .replace("    shell();", &format!("    trust_also(underpromote &test_root[0] to black rook, {});\n    shell();", bytes.len()));
    assert!(changed.contains("test_root = ") && changed.contains("trust_also("));
    std::fs::write(&file, changed).unwrap();
    (pc::compile(&file, &dir), servers, ports)
}

/// The desktop, and the letters to read it with
fn with_desktop(pc: &mut Pc) -> pc::Letters {
    pc.wait("pwny> ");
    pc.send("text\r");
    pc.wait("pwny> ");
    let letters = pc.learn_letters();
    pc.send("desktop\r");
    pc.wait("pwny> ");
    letters
}

/// Waits until a dot of the page in the Web window has a color.
fn wait_page_color(pc: &mut Pc, x: usize, y: usize, color: [u8; 3]) {
    pc.wait_picture(|(width, height, pixels)| (*width, *height) == (1024, 768) && pixels[((76 + y) * width + 21 + x) * 3..][..3] == color);
}

/// The browser gets pages with their sheets, follows links and servers that send it elsewhere, can be stopped, and says what is wrong.
#[test]
fn browses() {
    let page = |kind: &str, page: &str| vec![format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\r\n{page}", page.len()).into_bytes()];
    let packed = gzip(b"<!doctype html><title>First  page</title><base href='/a/'><link rel=stylesheet href='b/s.css?x=1'><link rel=stylesheet href='wrong.css'><a href='../moved#x'></a><a href='/slow'></a><a href='/picture'></a>");
    let mut slow = vec![b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<body style='background:#ff0000'>".to_vec()];
    slow.extend(vec![b"<p>slow".to_vec(); 300]);
    let (port, questions) = serve_answers(vec![
        ("/", vec![[format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n", packed.len()).as_bytes(), &packed].concat()]),
        // The address of a sheet in a sheet begins where that one is.
        ("/a/b/s.css?x=1", page("text/css", "@import 'deep.css'; body{margin:0} a{display:block;height:40px}")),
        ("/a/b/deep.css", page("text/css; charset=utf-8", "a{background:#0000ff}")),
        // This one isn't a sheet, so it changes nothing.
        ("/a/wrong.css", page("text/html", "a{background:#ff0000 !important}")),
        ("/moved", vec![b"HTTP/1.1 302 Found\r\nLocation: /b/second\r\nContent-Length: 0\r\n\r\n".to_vec()]),
        ("/b/second", page("text/html", "<title>Second</title><body style='margin:0'><div style='height:900px;background:#00ff00'></div><div id=x style='height:900px;background:#00ffff'></div>")),
        ("/slow", slow),
        ("/picture", page("image/png", "\u{1}\u{0}\u{2}")),
        ("/album", page("text/html", "<title>Album</title><link rel=stylesheet href='deep/p.css'><img src='deep/corners.png' width=40 height=40><img src='/deep/corners.png'>\
          <img src='none.png' alt='Nothing here'><img src='/picture'><div id=d></div>")),
        ("/deep/p.css", page("text/css", "body{margin:0}img{display:block}#d{height:60px;background:url(stripes.gif)}")),
        ("/deep/corners.png", vec![[&b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\n\r\n"[..], include_bytes!("images/corners.png")].concat()]),
        ("/deep/stripes.gif", vec![[&b"HTTP/1.1 200 OK\r\nContent-Type: image/gif\r\n\r\n"[..], include_bytes!("images/stripes.gif")].concat()]),
        ("/plain", page("text/plain", "<title>no title</title>")),
    ]);
    let mut pc = Pc::start(&build("net_browse", OS), &[IMITATED, &["-nic", "user,model=e1000"]].concat());
    let letters = with_desktop(&mut pc);
    pc.send(&format!("browse 10.0.2.2:{port}\r"));
    pc.wait("First page, ");
    pc.wait(" and 2 sheets, 1 missing\n");
    wait_page_color(&mut pc, 700, 20, [0, 0, 0xff]);
    pc.wait_text(&letters, "Unsafe");
    pc.point(521, 90);
    pc.wait_text(&letters, &format!("http://10.0.2.2:{port}/moved"));
    pc.click(521, 90);
    pc.wait("Second, ");
    wait_page_color(&mut pc, 700, 5, [0, 0xff, 0xff]);
    pc.wait_text(&letters, &format!("http://10.0.2.2:{port}/b/second"));
    pc.press("backspace");
    wait_page_color(&mut pc, 700, 20, [0, 0, 0xff]);
    // Whoever is stopped leaves the old page there, and only the last of several clicks counts.
    pc.click(521, 76 + 60);
    pc.wait_text(&letters, "waiting for the server");
    pc.press("esc");
    pc.wait("stopped\n");
    wait_page_color(&mut pc, 700, 20, [0, 0, 0xff]);
    pc.wait_text(&letters, "Reload");
    pc.click(521, 76 + 60);
    pc.wait_text(&letters, "waiting for the server");
    pc.click(521, 76 + 60);
    pc.click(521, 76 + 20);
    pc.wait("Second, ");
    wait_page_color(&mut pc, 700, 5, [0, 0xff, 0xff]);
    pc.press("backspace");
    wait_page_color(&mut pc, 700, 20, [0, 0, 0xff]);
    pc.click(521, 76 + 100);
    pc.wait("the page can't be shown\n");
    pc.wait_text(&letters, "Error");
    pc.send(&format!("browse http://10.0.2.2:{port}/plain\r"));
    pc.wait("/plain\n23 bytes\n");
    // The page is there first, and then each of its pictures, once. An address in a sheet begins where the sheet is.
    pc.send(&format!("browse 10.0.2.2:{port}/album\r"));
    pc.wait("Album, ");
    pc.wait(" and 1 sheet\n");
    pc.wait("2 pictures, 2 missing\n");
    wait_page_color(&mut pc, 30, 10, [0, 0xff, 0]);
    wait_page_color(&mut pc, 5, 45, [0xff, 0, 0]);
    wait_page_color(&mut pc, 1, 100, [0, 0x80, 0x80]);
    assert_eq!(questions.lock().unwrap().iter().filter(|q| q.starts_with("GET /deep/corners.png ")).count(), 1);
    pc.send(&format!("browse 10.0.2.2:{port}/nothing\r"));
    pc.wait("8 bytes\n");
    // Without `http://`, it tries the encrypted way, and never the other one by itself.
    pc.send("browse localhost\r");
    pc.wait("the other side refuses it\nthe page can't be shown\n");
    pc.wait_text(&letters, "https://localhost/");
    pc.send("browse nothing.invalid\r");
    pc.wait("there is no address for this name\nthe page can't be shown\n");
    pc.send("browse ftp://localhost\r");
    pc.wait("pwny> ");
    pc.send("test\r");
    pc.wait("taken and given back");
    // Some sites refuse whoever doesn't ask as browsers do. Only a page is asked for as a page.
    for (path, accepts) in [("/", "text/html,application/xhtml+xml,*/*;q=0.8"), ("/a/b/s.css?x=1", "*/*"), ("/deep/corners.png", "*/*")] {
        let question = questions.lock().unwrap().iter().find(|q| q.starts_with(&format!("GET {path} "))).unwrap().clone();
        for line in ["User-Agent: PwnSlopSy/1.0", &format!("Accept: {accepts}"), "Accept-Language: en", "Connection: keep-alive"] {
            assert!(question.contains(&format!("\r\n{line}\r\n")), "{line}: {question}");
        }
    }
    // The server would wait for more questions, but the browser hangs up as soon as it has everything.
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let open = server.local_addr().unwrap().port();
    let line = std::thread::spawn(move || {
        use std::io::{Read, Write};
        let mut line = server.accept().unwrap().0;
        line.set_read_timeout(Some(std::time::Duration::from_secs(20))).unwrap();
        let (mut asked, mut bytes) = (Vec::new(), [0; 1024]);
        while !asked.ends_with(b"\r\n\r\n") {
            let count = line.read(&mut bytes).unwrap();
            assert!(count > 0, "no whole question");
            asked.extend(&bytes[..count]);
        }
        line.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 17\r\n\r\n<p>still open</p>").unwrap();
        match line.read(&mut bytes) {
            Ok(count) => count == 0,
            Err(e) => e.kind() == std::io::ErrorKind::ConnectionReset,
        }
    });
    pc.send(&format!("browse http://10.0.2.2:{open}/\r"));
    pc.wait("17 bytes\n");
    assert!(line.join().unwrap(), "the browser didn't hang up");
    // Whoever is stopped right after connecting asks nothing.
    let asked: Vec<String> = questions.lock().unwrap().iter().map(|q| q.split(' ').nth(1).unwrap_or("").to_string()).collect();
    assert_eq!(asked[..6], ["/", "/a/b/s.css?x=1", "/a/b/deep.css", "/a/wrong.css", "/moved", "/b/second"], "{asked:?}");
}

/// The lock is only closed for who can prove who they are, and nothing comes into such a page without encryption.
#[test]
fn browses_with_a_lock() {
    let (image, mut servers, ports) = with_authority("net_browse_tls");
    let (plain, web, expired) = (ports[0], ports[1], ports[3]);
    let mut pc = Pc::start(&image, &[IMITATED, &["-nic", "user,model=e1000"]].concat());
    let letters = with_desktop(&mut pc);
    pc.send(&format!("browse https://10.0.2.2:{web}/page\r"));
    pc.wait("Hidden, ");
    pc.wait(" and 1 sheet, 1 missing\n");
    wait_page_color(&mut pc, 500, 300, [0x12, 0x34, 0x56]);
    pc.wait_text(&letters, "would have come without encryption");
    pc.click_text(&letters, "Secure");
    pc.wait_text(&letters, "trusted, because of your own authority");
    pc.wait_text(&letters, "signed by Middle?of the board, with ECDSA and SHA-256");
    pc.click(521, 300);
    wait_page_color(&mut pc, 500, 300, [0x12, 0x34, 0x56]);
    // A server that sends us to a page without encryption opens the lock.
    pc.send(&format!("browse https://10.0.2.2:{web}/down\r"));
    pc.wait_text(&letters, &format!("http://10.0.2.2:{plain}/"));
    pc.wait_text(&letters, "Unsafe");
    pc.send(&format!("browse https://10.0.2.2:{expired}/page\r"));
    pc.wait("the server's certificate is no good: it has run out\nthe page can't be shown\n");
    pc.wait_text(&letters, "Error");
    // A page that was cut off could mean something else, so it isn't shown.
    pc.send(&format!("browse https://10.0.2.2:{web}/cut\r"));
    pc.wait("the page can't be shown\n");
    drop(pc);
    drop(servers.stdin.take());
    let mut says = String::new();
    std::io::Read::read_to_string(servers.stdout.as_mut().unwrap(), &mut says).unwrap();
    servers.wait().unwrap();
    assert_eq!(says, "0 trusted\n");
}

/// Somebody fills in forms and sends them. Cookies go back to the site they came from, and other sites can't use them.
#[test]
fn sends_forms_and_keeps_cookies() {
    let answer = |more: &str, page: &str| vec![format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n{more}Content-Length: {}\r\n\r\n{page}", page.len()).into_bytes()];
    let style = "<style>body{margin:0}a,button,input,select,label,summary,div{display:block;box-sizing:border-box;width:900px;height:40px;margin:0;border:0}</style>";
    let (port, questions) = serve_answers(vec![
        ("/", answer("Set-Cookie: seen=1\r\n", &format!("<title>Front</title>{style}<form action=in method=post><input name=who autofocus><input name=word type=password>\
          <input name=box type=checkbox id=box value='a b'><label for=box>box</label><select name=piece><option>rook<option>queen<option value=k>knight</select>\
          <input name=need required><button name=go value=1>Go</button></form><div style='background:#ff0000'></div>\
          <style>input:checked+label{{background:#00ff00}}</style><details><summary>more</summary><div style='background:#0000ff'></div></details>"))),
        ("/in", vec![b"HTTP/1.1 303 See Other\r\nSet-Cookie: user=7; HttpOnly; SameSite=Lax\r\nSet-Cookie: secret=9; SameSite=Strict\r\nLocation: /home\r\nContent-Length: 0\r\n\r\n".to_vec()]),
        ("/home", answer("", &format!("<title>Home</title>{style}<form action=/keep method=post><input name=text value=twice><button>Keep</button></form><div style='background:#00ffff'></div>"))),
        ("/keep", answer("", &format!("<title>Kept</title>{style}<div style='background:#ff00ff'></div>"))),
        ("/other", answer("Set-Cookie: theirs=5\r\n", &format!("<title>Other</title>{style}<a href='//10.0.2.2:PORT_/home'>link</a><form action='//10.0.2.2:PORT_/keep' method=post><button>form</button></form>\
          <img src='//10.0.2.2:PORT_/picture'>"))),
    ]);
    // The same server under another address is another site for the browser.
    let relay = format!("user,model=e1000,guestfwd=tcp:10.0.2.7:80-cmd:python3 {}/tests/relay.py {port}", env!("CARGO_MANIFEST_DIR"));
    let mut pc = Pc::start(&build("net_forms", OS), &[IMITATED, &["-nic", &relay]].concat());
    let letters = with_desktop(&mut pc);
    let here = format!("http://10.0.2.2:{port}");
    // What the last question for a path was
    let asked = |what: &str| questions.lock().unwrap().iter().rev().find(|q| q.starts_with(what)).unwrap_or_else(|| panic!("nobody asked {what}")).clone();
    let row = |pc: &mut Pc, number: usize| pc.click(521, 76 + 40 * number + 20);

    pc.send(&format!("browse {here}\r"));
    pc.wait("Front, ");
    pc.wait("pwny> ");
    assert!(!asked("GET / ").contains("Cookie"));
    pc.press("p a w n");
    pc.press("tab");
    pc.press("e 4");
    pc.wait_text(&letters, "Everybody on the way can read what you type here");
    // A click on the words ticks the box, and the sheet sees that.
    row(&mut pc, 3);
    wait_page_color(&mut pc, 700, 140, [0, 0xff, 0]);
    row(&mut pc, 4);
    pc.press("down");
    pc.press("down");
    pc.press("ret");
    row(&mut pc, 6);
    pc.wait_text(&letters, "This has to be filled in first.");
    pc.press("shift-7");
    row(&mut pc, 8);
    wait_page_color(&mut pc, 700, 380, [0, 0, 0xff]);
    row(&mut pc, 6);
    pc.wait("Home, ");
    let form = asked("POST /in ");
    assert!(form.ends_with("\r\n\r\nwho=pawn&word=e4&box=a+b&piece=k&need=%26&go=1"), "{form}");
    assert!(form.contains(&format!("\r\nOrigin: {here}\r\n")) && form.contains("\r\nContent-Type: application/x-www-form-urlencoded\r\n"), "{form}");
    assert!(form.contains("\r\nCookie: seen=1\r\n"), "{form}");
    let home = asked("GET /home ");
    assert!(home.contains("\r\nCookie: seen=1; user=7; secret=9\r\n") && !home.contains("Origin"), "{home}");
    wait_page_color(&mut pc, 700, 100, [0, 0xff, 0xff]);

    // No form is sent twice before somebody has wanted that twice.
    row(&mut pc, 1);
    pc.wait("Kept, ");
    wait_page_color(&mut pc, 700, 20, [0xff, 0, 0xff]);
    let kept = || questions.lock().unwrap().iter().filter(|q| q.starts_with("POST /keep ")).count();
    pc.press("ctrl-r");
    pc.wait_text(&letters, "This would send the form once more.");
    assert_eq!(kept(), 1);
    pc.press("ctrl-r");
    pc.wait("Kept, ");
    assert_eq!(kept(), 2);
    assert!(asked("POST /keep ").ends_with("\r\n\r\ntext=twice"));
    pc.press("backspace");
    wait_page_color(&mut pc, 700, 100, [0, 0xff, 0xff]);
    pc.click(76, 55);
    pc.wait("the page can't be shown\n");
    assert_eq!(kept(), 2);

    // Another site: its pictures come without cookies, a link only brings along what the cookie allows, and a form nothing.
    pc.send("browse http://10.0.2.7/other\r");
    pc.wait("Other, ");
    pc.wait("0 pictures, 1 missing\n");
    assert!(!asked("GET /other ").contains("Cookie") && !asked("GET /picture ").contains("Cookie"));
    row(&mut pc, 1);
    pc.wait("Kept, ");
    let form = asked("POST /keep ");
    assert!(form.contains("\r\nOrigin: http://10.0.2.7\r\n") && !form.contains("user=7") && !form.contains("secret=9"), "{form}");
    pc.press("backspace");
    pc.wait("0 pictures, 1 missing\n");
    row(&mut pc, 0);
    pc.wait("Home, ");
    let home = asked("GET /home ");
    assert!(home.contains("user=7") && !home.contains("secret=9") && !home.contains("theirs"), "{home}");
    assert!(asked("GET /other ").contains("\r\nCookie: theirs=5\r\n"));

    pc.send("cookies\r");
    pc.wait("10.0.2.2/  secret, until the PC is off\n");
    pc.send("cookies forget 10.0.2.7\r");
    pc.wait("1 cookie forgotten\n");
    pc.click_text(&letters, "Unsafe");
    pc.wait_text(&letters, "Cookies that this site has here: 3");
    pc.click_text(&letters, "Forget them");
    pc.wait_text(&letters, "This site has no cookies here.");
    pc.send("cookies\r");
    pc.wait("there are no cookies\n");
}

/// What came once comes from the disk as long as it is good, but never for another site. Files are saved, and bookmarks and the history are there after a restart.
#[test]
fn keeps_things_on_the_disk() {
    let answer = |more: &str, page: &str| vec![format!("HTTP/1.1 200 OK\r\n{more}Content-Length: {}\r\n\r\n{page}", page.len()).into_bytes()];
    let style = "<style>body{margin:0}a,div{display:block;height:40px}</style>";
    let large: Vec<u8> = (0..150_000u32).map(|i| (i * 167 ^ i >> 8) as u8).collect();
    let mut slow = vec![b"HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\n\r\n".to_vec()];
    slow.extend(vec![vec![b'z'; 1000]; 300]);
    let (port, questions) = serve_answers(vec![
        ("/", answer("Content-Type: text/html\r\nETag: \"v1\"\r\n", &format!("<title>Front & <b></title>{style}<link rel=stylesheet href=s.css><div id=d></div><a href=/file></a><a href=/slow></a><a download href=/second></a><img src=p.png width=40 height=40>"))),
        ("/ 304", vec![b"HTTP/1.1 304 Not Modified\r\nETag: \"v1\"\r\n\r\n".to_vec()]),
        ("/s.css", answer("Content-Type: text/css\r\nCache-Control: max-age=600\r\n", "#d{background:#00ff00}")),
        ("/p.png", vec![[&b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nCache-Control: no-store\r\n\r\n"[..], include_bytes!("images/corners.png")].concat()]),
        ("/second", answer("Content-Type: text/html\r\nCache-Control: max-age=600\r\n", &format!("<title>Second</title>{style}<div style='background:#0000ff'></div>"))),
        ("/mine", answer("Content-Type: text/html\r\nCache-Control: max-age=600\r\nVary: Cookie\r\nSet-Cookie: a=1\r\n", "<title>Mine</title>mine")),
        ("/file", vec![format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"../large file.bin\"\r\nContent-Length: {}\r\n\r\n", large.len()).into_bytes(), large.clone()]),
        ("/slow", slow),
        ("/cut", vec![b"HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: 99\r\n\r\nabc".to_vec()]),
        ("/other", answer("Content-Type: text/html\r\n", &format!("<title>Other</title>{style}<link rel=stylesheet href='//10.0.2.2:PORT_/s.css'><div id=d></div>"))),
    ]);
    let relay = format!("user,model=e1000,guestfwd=tcp:10.0.2.7:80-cmd:python3 {}/tests/relay.py {port}", env!("CARGO_MANIFEST_DIR"));
    let image = build("net_keeps", OS);
    let (disk, _) = disk_with_file(&image, 10);
    let drive = format!("format=raw,index=2,file={disk}");
    let options = [IMITATED, &["-nic", &relay, "-drive", &drive]].concat();
    let here = format!("http://10.0.2.2:{port}");
    let asked = |what: &str| questions.lock().unwrap().iter().filter(|q| q.starts_with(what)).cloned().collect::<Vec<_>>();
    let row = |pc: &mut Pc, number: usize| pc.click(521, 76 + 40 * number + 20);

    let mut pc = Pc::start(&image, &options);
    let letters = with_desktop(&mut pc);
    pc.send(&format!("browse {here}\r"));
    pc.wait("Front & <b>, ");
    pc.wait(" and 1 sheet\n");
    pc.wait("1 picture\n");
    wait_page_color(&mut pc, 700, 20, [0, 0xff, 0]);
    pc.send(&format!("browse {here}/second\r"));
    pc.wait("Second, ");
    // Going back asks for nothing but the picture, which nobody may keep.
    pc.click(521, 300);
    pc.press("backspace");
    pc.wait(" and 1 sheet, 2 from the disk\n");
    pc.wait("1 picture\n");
    wait_page_color(&mut pc, 700, 20, [0, 0xff, 0]);
    assert_eq!((asked("GET / ").len(), asked("GET /s.css ").len(), asked("GET /p.png ").len()), (1, 1, 2));
    // A new visit has to ask whether the page is still the same, and its sheet is good for ten minutes.
    pc.send(&format!("browse {here}\r"));
    pc.wait(" and 1 sheet, 2 from the disk\n");
    pc.wait("1 picture\n");
    assert_eq!((asked("GET / ").len(), asked("GET /s.css ").len()), (2, 1));
    assert!(!asked_again(&asked("GET / ")[0]) && asked("GET / ")[1].contains("\r\nIf-None-Match: \"v1\"\r\n"));
    pc.send(&format!("browse {here}/second\r"));
    pc.wait("Second, ");
    pc.wait(", 1 from the disk\n");
    assert_eq!(asked("GET /second ").len(), 1);
    // To load it again means all of it.
    pc.click(521, 300);
    pc.press("ctrl-r");
    pc.wait("Second, ");
    pc.wait("pwny> ");
    assert!(asked("GET /second ")[1].contains("\r\nCache-Control: max-age=0\r\n"));
    // With another cookie, it's another page.
    for from_disk in ["bytes\n", "bytes\n", "bytes, 1 from the disk\n"] {
        pc.send(&format!("browse {here}/mine\r"));
        pc.wait("Mine, ");
        pc.wait(from_disk);
    }
    assert_eq!(asked("GET /mine ").len(), 2);
    // Another site can't find out what this one has made us get.
    pc.send("browse http://10.0.2.7/other\r");
    pc.wait("Other, ");
    pc.wait(" and 1 sheet\n");
    wait_page_color(&mut pc, 700, 20, [0, 0xff, 0]);
    assert_eq!(asked("GET /s.css ").len(), 2);

    // Files go to the disk, each with a name of its own, and the page stays.
    pc.send(&format!("browse {here}\r"));
    pc.wait("1 picture\n");
    for name in ["large file", "large file-2"] {
        row(&mut pc, 1);
        pc.wait(&format!("/downloads/{name}.bin: 150000 bytes saved\n"));
        pc.wait_text(&letters, "150000 bytes saved");
        pc.wait("pwny> ");
    }
    row(&mut pc, 2);
    pc.wait_text(&letters, "saving it in /downloads");
    pc.press("esc");
    pc.wait("stopped, so nothing is saved\n");
    row(&mut pc, 3);
    pc.wait("/downloads/second.html: ");
    pc.wait("pwny> ");
    pc.click(521, 400);
    pc.press("ctrl-s");
    pc.wait("/downloads/index.html: ");
    pc.wait("pwny> ");
    wait_page_color(&mut pc, 700, 20, [0, 0xff, 0]);
    pc.send(&format!("browse {here}/cut\r"));
    pc.wait("nothing is saved: the answer ended too early\n");

    pc.press("ctrl-d");
    pc.wait_text(&letters, "This page is a bookmark now.");
    pc.send(&format!("bookmarks add {here}/second?a&b\r"));
    pc.wait("pwny> ");
    pc.send(&format!("bookmarks remove {here}/nothing\rbookmarks\r"));
    pc.wait(&format!("{here}/\n{here}/second?a&b\n"));
    pc.send("history\r");
    pc.wait(&format!("{here}/\nhttp://10.0.2.7/other\n{here}/mine\n{here}/second\npwny> "));
    drop(pc);
    files_tool(&["check", &disk]);

    // All of that is still there when the PC starts again.
    let before = questions.lock().unwrap().len();
    let mut pc = Pc::start(&image, &options);
    let letters = with_desktop(&mut pc);
    pc.send("browse\r");
    pc.wait("pwny> ");
    pc.click_text(&letters, "Bookmarks");
    pc.wait("Bookmarks, ");
    pc.wait_text(&letters, "/browser/bookmarks.html");
    pc.send(&format!("browse {here}/second\r"));
    pc.wait("Second, ");
    pc.wait(", 1 from the disk\n");
    wait_page_color(&mut pc, 700, 20, [0, 0, 0xff]);
    assert_eq!(questions.lock().unwrap().len(), before);
    pc.send("browse /downloads\r");
    pc.wait("/downloads, ");
    pc.wait_text(&letters, "/downloads/");
    pc.send("cache\r");
    pc.wait(" files from the web with ");
    pc.send("cache forget\rcache\r");
    pc.wait("files forgotten\n");
    pc.wait("0 files from the web with 0 KiB");
    pc.send("history forget\rhistory\r");
    pc.wait("the history is empty now\n");
    pc.wait("nothing is in here\n");
    pc.send(&format!("browse {here}/second\r"));
    pc.wait("Second, ");
    pc.wait("pwny> ");
    assert_eq!(asked("GET /second ").len(), 4);
    pc.send("test\r");
    pc.wait("taken and given back");
    drop(pc);
    files_tool(&["check", &disk]);
    let to = image.parent().unwrap().join("to");
    let _ = std::fs::remove_dir_all(&to);
    files_tool(&["get", &disk, "/downloads", to.to_str().unwrap()]);
    let find = |name: &str| [to.join(name), to.join("downloads").join(name)].into_iter().find_map(|path| std::fs::read(path).ok());
    assert!(find("large file.bin").unwrap() == large && find("large file-2.bin").unwrap() == large);
    assert!(find("second.html").unwrap().starts_with(b"<title>Second") && find("slow").is_none() && find("cut").is_none());
}

/// `get`, `nc`, `speed` and `tls` with OpenSSL on the other side. Servers that can't prove who they are get nothing.
#[test]
fn encrypts() {
    let (image, mut servers, ports) = with_authority("net_tls");
    let [plain, web, echo, expired, other, stranger, old, early, forged, pretender, borrowed, middle, later] = ports[..] else { panic!("{ports:?}") };
    let (disk, large) = disk_with_file(&image, 300_000);
    let drive = format!("format=raw,index=2,file={disk}");
    let mut pc = Pc::start(&image, &[IMITATED, &["-nic", "user,model=e1000", "-drive", &drive]].concat());
    pc.wait("pwny> ");
    // Something that is typed. Before the greeting is over, keys would wait for the prompt.
    pc.send(&format!("nc --tls 10.0.2.2 {echo}\r"));
    pc.wait("connected. ");
    pc.send("hello\rking\x04");
    pc.wait("nothing more is sent\nhello\nking\npwny> ");
    let mut order = |what: &str, answers: &[&str]| {
        pc.send(&format!("{what}\r"));
        for answer in answers {
            pc.wait(answer);
        }
        pc.wait("pwny> ");
    };
    let here = format!("https://10.0.2.2:{web}");
    order(&format!("get {here}"), &["well hidden\n"]);
    // The end is only where the server says so. Otherwise somebody could cut a page short.
    order(&format!("get {here}/large page"), &["/page: 300000 bytes in "]);
    order(&format!("get {here}/cut page"), &["the connection was cut off, so something may be missing\n"]);
    order(&format!("get {here}/down"), &[&format!("it goes on at http://10.0.2.2:{plain}/, and that isn't encrypted\nfor everybody\n")]);
    order(&format!("speed {here}/large"), &["down  300000 bytes in "]);

    // More than fits into the buffers, in both directions.
    order(&format!("nc --tls 10.0.2.2 {echo} < large > back"), &["sent 300000 bytes\n", "/back: 300000 bytes in "]);
    order(&format!("nc --hash --tls 10.0.2.2 {echo} < large"), &["300000 bytes in "]);
    order("nc --tls --listen 90", &["--tls only works when you call\n"]);

    order(&format!("tls 10.0.2.2 {echo}"), &[
        "the greeting took ",
        "TLS 1.3 with X25519 and ChaCha20-Poly1305. The server signs with RSA-PSS and SHA-256\n",
        "1. Rook\n   for 10.0.2.2, rook.example\n   signed by Middle?of the board, with ECDSA and SHA-256\n",
        "   valid from 2020-01-01 00:00:00 to 2040-01-01 00:00:00, ",
        " more days\n   key: RSA, 2048 bits\n",
        "2. Middle?of the board\n   signed by Test Root, with ECDSA and SHA-256\n",
        "   key: ECDSA, P-384\ntrusted, because of your own authority\n",
    ]);

    // Those who are refused. `tls` still shows what they have.
    let bad = "the server's certificate is no good: ";
    for (port, why, shows) in [
        (expired, format!("{bad}it has run out\n"), "to 2021-01-01 00:00:00\n"),
        (other, format!("{bad}it's for another name\n"), "for pawn.example, rook.example\n"),
        (stranger, format!("{bad}nobody we trust has signed it\n"), "signed by Nobody, "),
        (old, "the server only knows other versions of TLS\n".to_string(), "the greeting took "),
        (plain, "the server doesn't speak TLS there\n".to_string(), "the greeting took "),
        (early, format!("{bad}it isn't valid yet\n"), "valid from 2039-01-01 00:00:00 "),
        (forged, format!("{bad}a signature is wrong\n"), "signed by Middle?of the board, "),
        (pretender, format!("{bad}a signature is wrong\n"), "signed by Test Root, "),
        (borrowed, format!("{bad}somebody who signed it isn't allowed to sign\n"), "signed by Rook, "),
        (middle, "something was changed on the way\n".to_string(), "the greeting took "),
    ] {
        order(&format!("get https://10.0.2.2:{port}/ page"), &[&why]);
        order(&format!("nc --tls 10.0.2.2 {port} secret"), &[&why]);
        order(&format!("tls 10.0.2.2 {port}"), &[shows, &why]);
    }
    // Somebody who only starts to change things after the greeting. What came until then isn't a page.
    order(&format!("get https://10.0.2.2:{later}/large broken"), &["something was changed on the way\n"]);
    order("tls", &["it goes like this: tls HOST"]);
    order("tls localhost 0", &["0 isn't a port"]);
    order("tls localhost 1", &["the other side refuses it"]);
    order("test", &["taken and given back"]);
    assert_eq!(pc.got.matches("trusted, because of").count(), 1);
    drop(pc);
    // None of the bad servers has seen the end of a greeting, so they can't have read anything of ours.
    drop(servers.stdin.take());
    let mut says = String::new();
    std::io::Read::read_to_string(servers.stdout.as_mut().unwrap(), &mut says).unwrap();
    servers.wait().unwrap();
    assert_eq!(says, "0 trusted\n");
    assert!(files_tool(&["check", &disk]).starts_with("no mistakes: 3 files and folders"));
    for name in ["/page", "/back"] {
        let to = image.with_file_name("got");
        let _ = std::fs::remove_file(&to);
        files_tool(&["get", &disk, name, to.to_str().unwrap()]);
        assert!(std::fs::read(&to).unwrap() == large, "a wrong byte in {name}");
    }
}

/// A processor without random numbers, so nobody may make keys.
#[test]
fn needs_random_numbers() {
    let options = ["-cpu", "max,-rdrand,-rdseed", "-nic", "user,model=e1000"];
    let mut pc = Pc::start(&build("net_random", OS), &options);
    pc.wait("pwny> ");
    pc.send("tls 10.0.2.2 1\r");
    pc.wait("there are no good random numbers for keys");
    pc.wait("pwny> ");
}

fn files_tool(arguments: &[&str]) -> String {
    let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/os/files.py");
    let out = std::process::Command::new("python3").arg(tool).args(arguments).output().unwrap();
    assert!(out.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// A disk with the file `/large`, and what is in it.
fn disk_with_file(image: &std::path::Path, bytes: u32) -> (String, Vec<u8>) {
    let dir = image.parent().unwrap();
    let from = dir.join("from");
    std::fs::create_dir_all(&from).unwrap();
    let large: Vec<u8> = (0..bytes).map(|i| (i * 167 ^ i >> 8) as u8).collect();
    std::fs::write(from.join("large"), &large).unwrap();
    let disk = dir.join("files.img").to_str().unwrap().to_string();
    files_tool(&["make", &disk, "8", from.to_str().unwrap()]);
    (disk, large)
}

/// Lines that somebody types, and files in both directions, with Linux on the other side. The PC calls, and is called.
#[test]
fn passes_text_and_files() {
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    let image = build("net_pass", OS);
    let (disk, large) = disk_with_file(&image, 1_000_001);
    let door = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let nic = format!("user,model=e1000,hostfwd=tcp:{door}-:90");
    let drive = format!("format=raw,index=2,file={disk}");
    let mut pc = Pc::start(&image, &[IMITATED, &["-nic", &nic, "-drive", &drive]].concat());
    pc.wait("pwny> ");
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let there = format!("10.0.2.2 {}", server.local_addr().unwrap().port());
    let patient = |line: TcpStream| {
        line.set_read_timeout(Some(std::time::Duration::from_secs(25))).unwrap();
        line
    };
    let accept = || patient(server.accept().unwrap().0);
    let hear = |line: &mut TcpStream, text: &str| {
        let mut bytes = vec![0; text.len()];
        line.read_exact(&mut bytes).unwrap();
        assert_eq!(String::from_utf8_lossy(&bytes), text);
    };
    let all = |mut line: &TcpStream| {
        let mut bytes = Vec::new();
        line.read_to_end(&mut bytes).unwrap();
        bytes
    };

    // Typing. An answer comes in the middle of a line, which goes on behind it.
    pc.send(&format!("nc {there}\r"));
    let mut line = accept();
    pc.wait("connected. ");
    pc.send("hellp\x7fo\r");
    hear(&mut line, "hello\n");
    pc.send("how are");
    pc.wait("how are");
    line.write_all(b"good evening\n").unwrap();
    pc.wait("good evening\nhow are");
    pc.send(" you?\rlast\x04");
    hear(&mut line, "how are you?\nlast");
    assert_eq!(all(&line), b"");
    pc.wait("nothing more is sent\n");
    line.write_all(b"goodbye").unwrap();
    drop(line);
    pc.wait("goodbye\npwny> ");

    // Files, to somebody and from somebody, and both at once with some words in front.
    pc.send(&format!("nc {there} < large\r"));
    let mut line = accept();
    assert!(all(&line) == large, "a wrong byte");
    pc.wait("sent 1000001 bytes\n");
    line.write_all(b"thanks").unwrap();
    drop(line);
    pc.wait("thanks\npwny> ");
    pc.send(&format!("nc {there} here it comes < large > both\r"));
    let line = accept();
    let mut other = line.try_clone().unwrap();
    let back: Vec<u8> = large.iter().rev().copied().collect();
    let sends = {
        let back = back.clone();
        std::thread::spawn(move || {
            other.write_all(&back).unwrap();
            other.shutdown(Shutdown::Write).unwrap();
        })
    };
    let heard = all(&line);
    sends.join().unwrap();
    assert!(heard[..14] == *b"here it comes\n" && heard[14..] == large[..], "a wrong byte");
    drop(line);
    pc.wait("/both: 1000001 bytes in ");
    pc.wait("pwny> ");

    // Somebody calls: to bring a file, and to get one. After the first caller, nobody listens any more.
    pc.send("nc --listen 90 > brought\r");
    pc.wait("Escape ends it\n");
    let mut line = patient(TcpStream::connect(door).unwrap());
    line.write_all(&large).unwrap();
    line.shutdown(Shutdown::Write).unwrap();
    pc.wait(" calls\nconnected. ");
    pc.wait("/brought: 1000001 bytes in ");
    pc.wait("pwny> ");
    pc.send("nc --listen 90 < large\r");
    pc.wait("Escape ends it\n");
    let line = patient(TcpStream::connect(door).unwrap());
    assert!(all(&line) == large, "a wrong byte");
    drop(line);
    pc.wait("sent 1000001 bytes\npwny> ");
    // Two callers, who both hear what is typed.
    pc.send("nc --listen 90\r");
    pc.wait("Escape ends it\n");
    let mut lines = [0, 1].map(|_| {
        let line = patient(TcpStream::connect(door).unwrap());
        pc.wait(" calls\n");
        line
    });
    pc.send("good morning\r");
    for line in &mut lines {
        hear(line, "good morning\n");
    }
    lines[1].write_all(b"for you, too").unwrap();
    pc.wait("says: for you, too\n");
    pc.send("\x1b");
    pc.wait("stopped\npwny> ");

    for (order, answer) in [
        (format!("nc {there} <"), "it goes like this: < FILE, or > FILE"),
        (format!("nc {there} < nothing"), "nothing: "),
        (format!("nc {there} < /"), "this is a folder"),
        (format!("nc {there} > no/file"), "no/file: "),
        (format!("nc {there} > a > b"), "only one file each way"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(answer);
        pc.wait("pwny> ");
    }
    pc.send("test\r");
    pc.wait("taken and given back");
    drop(pc);
    assert!(files_tool(&["check", &disk]).starts_with("no mistakes: 3 files and folders"));
    for (name, right) in [("/both", &back), ("/brought", &large)] {
        let to = image.with_file_name("got");
        let _ = std::fs::remove_file(&to);
        files_tool(&["get", &disk, name, to.to_str().unwrap()]);
        assert!(std::fs::read(&to).unwrap() == *right, "a wrong byte in {name}");
    }
}

/// If a file doesn't get through as a whole, both sides know. Escape keeps what has come, and Ctrl+C doesn't.
#[test]
fn knows_half_a_file() {
    let image = build("net_half", OS);
    let (disk, large) = disk_with_file(&image, 1_000_000);
    let net = Net::new(&image);
    let drive = format!("format=raw,index=2,file={disk}");
    let mut pc = Pc::start(&image, &[IMITATED, CABLE, &["-drive", &drive]].concat());
    pc.wait("pwny> ");
    net.give_address(&mut pc);
    net.ask_for_pc(&mut pc);
    // The PC sends, and stops before it is done. That must not look like the end.
    for key in ["\x1b", "\x03"] {
        pc.send("nc 10.9.8.1 90 < large\r");
        let peer = Peer::accept(&net, &mut pc, 90, 1000);
        let first = peer.hear(&mut pc).data;
        assert!(!first.is_empty() && large.starts_with(&first));
        pc.send(key);
        pc.wait("stopped\nnot all of the file was sent\n");
        loop {
            let says = peer.hear(&mut pc).says;
            assert_eq!(says & END, 0);
            if says & RESET != 0 {
                break;
            }
        }
        pc.wait("pwny> ");
    }
    // The other side breaks it: a file that was there stays.
    let get = |pc: &mut Pc, port: u16, name: &str, text: &[u8]| {
        pc.send(&format!("nc 10.9.8.1 {port} > {name}\r"));
        let mut peer = Peer::accept(&net, pc, port, 1000);
        pc.wait("connected. ");
        if !text.is_empty() {
            peer.send(0, text);
            peer.hear_answer(pc);
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        peer
    };
    get(&mut pc, 91, "large", b"half").send(RESET, &[]);
    pc.wait("the other side has ended it\nnothing was saved\npwny> ");
    for (port, key, text) in [(92, "\x03", &b"half"[..]), (93, "\x1b", b"")] {
        get(&mut pc, port, "large", text);
        pc.send(key);
        pc.wait("stopped\nnothing was saved\npwny> ");
    }
    get(&mut pc, 94, "kept", b"enough");
    pc.send("\x1b");
    pc.wait("stopped\n/kept: 6 bytes in ");
    pc.wait("pwny> ");
    pc.send("cat kept\rls\r");
    pc.wait("enough\n");
    pc.wait("     1000000  ");
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// How often `ping` asks and with how much, what counts as an answer, and that Escape ends it.
#[test]
fn counts_pings() {
    let (net, mut pc) = online("net_pings");
    net.ask_for_pc(&mut pc);
    let is_ping = |f: &[u8]| f[12..14] == [8, 0] && f[23] == 1 && f[34] == 8;
    let answer = |ask: &[u8]| {
        let length = usize::from(u16::from_be_bytes([ask[16], ask[17]])) - 20;
        let mut answer = ask[34..34 + length].to_vec();
        answer[0] = 0;
        answer
    };
    pc.send("ping 1.2.3.4 3 1000\r");
    // Other bytes, or fewer of them. From somebody else it doesn't count at all.
    let ask = net.wait(&mut pc, is_ping);
    assert_eq!((ask.len(), ask[22]), (14 + 20 + 8 + 1000, 64));
    let mut other = answer(&ask);
    other[500] ^= 1;
    let mut stranger = packet(PC, PC_ADDRESS, 1, &icmp(answer(&ask)));
    stranger[29] = 9;
    stranger[24..26].fill(0);
    let sum = checksum(&stranger[14..34]).to_be_bytes();
    stranger[24..26].copy_from_slice(&sum);
    net.send(&stranger);
    net.send(&from([1, 2, 3, 4], &icmp(other)));
    pc.wait("1.2.3.4 answers with other bytes\n");
    let ask = net.wait(&mut pc, is_ping);
    net.send(&from([1, 2, 3, 4], &icmp(answer(&ask)[..900].to_vec())));
    pc.wait("1.2.3.4 answers with other bytes\n");
    let ask = net.wait(&mut pc, is_ping);
    net.send(&from([1, 2, 3, 4], &icmp(answer(&ask))));
    pc.wait("1.2.3.4 answers after ");
    pc.wait("3 sent, 1 answered, 2 lost. It took ");
    pc.wait("pwny> ");
    // Itself, with as much as possible and with nothing. What is typed meanwhile isn't lost.
    pc.send("ping 10.9.8.77 2 65507\rping localhost 1 0\r");
    pc.wait("2 sent, 2 answered, 0 lost. It took ");
    pc.wait("ping localhost 1 0\n10.9.8.77 answers after ");
    pc.wait("1 sent, 1 answered, 0 lost. It took ");
    pc.wait("pwny> ");
    pc.send("ping 10.9.8.77 60000\r");
    pc.wait("answers after ");
    pc.wait("answers after ");
    pc.send("\x1b");
    pc.wait("stopped\n");
    pc.wait(" answered, 0 lost. It took ");
    for (order, says) in [
        ("ping", "it goes like this: ping NAME"),
        ("ping 10.9.8.1 0", "how often?"),
        ("ping 10.9.8.1 many", "how often?"),
        ("ping 10.9.8.1 1 65508", "how many bytes? From 0 to 65507"),
        ("trace", "it goes like this: trace NAME"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(says);
        pc.wait("pwny> ");
    }
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// An ICMP message to the PC that says it is from `address`.
fn from(address: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut frame = packet(PC, PC_ADDRESS, 1, data);
    frame[26..30].copy_from_slice(&address);
    frame[24..26].fill(0);
    let sum = checksum(&frame[14..34]).to_be_bytes();
    frame[24..26].copy_from_slice(&sum);
    frame
}

/// `trace`, with this test as all the routers on the way.
#[test]
fn traces_the_way() {
    let (net, mut pc) = online("net_trace");
    net.ask_for_pc(&mut pc);
    let is_ping = |f: &[u8]| f[12..14] == [8, 0] && f[23] == 1 && f[34] == 8;
    // Three questions that may pass `routers` routers.
    let ask = |pc: &mut Pc, routers: u8| {
        [0, 1, 2].map(|_| {
            let ask = net.wait(pc, is_ping);
            assert_eq!((ask[22], checksum(&ask[14..34])), (routers, 0));
            ask
        })
    };
    let says = |kind: u8, code: u8, ask: &[u8]| icmp([&[kind, code, 0, 0, 0, 0, 0, 0], &ask[14..42]].concat());
    let echo = |ask: &[u8]| {
        let mut data = ask[34..74].to_vec();
        data[0] = 0;
        icmp(data)
    };
    pc.send("trace 1.2.3.4\r");
    pc.wait("the way to 1.2.3.4. Escape ends it\n");
    ask(&mut pc, 1).iter().for_each(|a| net.send(&from(OUR_ADDRESS, &says(11, 0, a))));
    pc.wait(" 1  10.9.8.1  ");
    // Only one of three, then nobody, then two different routers.
    let asked = ask(&mut pc, 2);
    net.send(&from([5, 5, 5, 5], &says(11, 0, &asked[1])));
    pc.wait(" 2  5.5.5.5  ");
    pc.wait(" ms, 2 without an answer\n");
    ask(&mut pc, 3);
    pc.wait(" 3  no answer\n");
    let asked = ask(&mut pc, 4);
    for (who, a) in [6, 7, 7].into_iter().zip(&asked) {
        net.send(&from([who; 4], &says(11, 0, a)));
    }
    pc.wait(" 4  6.6.6.6  ");
    pc.wait(" ms, 7.7.7.7  ");
    ask(&mut pc, 5).iter().for_each(|a| net.send(&from([1, 2, 3, 4], &echo(a))));
    pc.wait(" 5  1.2.3.4  ");
    pc.wait(" ms\npwny> ");
    // A router that knows no way on ends it, and so does Escape. Afterwards everybody passes as many routers as usual.
    pc.send("trace 1.2.3.4\r");
    ask(&mut pc, 1).iter().for_each(|a| net.send(&from(OUR_ADDRESS, &says(3, 1, a))));
    pc.wait(". It says: that computer can't be reached\npwny> ");
    pc.send("trace 1.2.3.4\r");
    ask(&mut pc, 1);
    pc.send("\x1b");
    pc.wait("stopped\npwny> ");
    pc.send("ping 1.2.3.4 1\r");
    let asked = net.wait(&mut pc, is_ping);
    assert_eq!(asked[22], 64);
    net.send(&from([1, 2, 3, 4], &icmp([&[0, 0, 0, 0], &asked[38..98]].concat())));
    pc.wait("1 sent, 1 answered, 0 lost. It took ");
    // Itself is no way at all.
    pc.send("trace localhost\r");
    pc.wait(" 1  10.9.8.77  ");
    pc.wait("pwny> ");
}

/// `dig` and `whois`, with this test as all of their servers.
#[test]
fn asks_about_names() {
    let (net, mut pc) = online("net_dig");
    net.ask_for_pc(&mut pc);
    let is_question = |f: &[u8]| f[12..14] == [8, 0] && f[23] == 17 && f[36..38] == [0, 53];
    // The next question: where it is from, what it says, and the name and the kind in it.
    let question = |pc: &mut Pc| {
        let frame = net.wait(pc, is_question);
        let end = 42 + u16::from_be_bytes([frame[38], frame[39]]) as usize - 8;
        let asked = frame[42..end].to_vec();
        let mut name = String::new();
        let mut at = 12;
        while asked[at] != 0 {
            let part = usize::from(asked[at]);
            name += &format!("{}.", String::from_utf8_lossy(&asked[at + 1..at + 1 + part]));
            at += part + 1;
        }
        assert_eq!(asked[at + 3..], [0, 1]);
        let kind = u16::from_be_bytes([asked[at + 1], asked[at + 2]]);
        (u16::from_be_bytes([frame[34], frame[35]]), asked, format!("{name} {kind}"), frame)
    };
    let answer = |port: u16, data: &[u8]| net.send(&udp(PC, PC_ADDRESS, (53, port), data));
    let mx = [&[0xc0, 12, 0, 15, 0, 1, 0, 0, 0, 9, 0, 9, 0, 10, 4][..], b"mail", &[0xc0, 12][..]].concat();

    pc.send("dig Chess.example mx\r");
    let (port, asked, what, _) = question(&mut pc);
    assert_eq!(what, "chess.example. 15");
    // Another number, another name, another kind and somebody else don't count.
    for at in [1, 14, 28] {
        let mut wrong = names_answer(&asked, 0x8180, 1, &[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 9, 0, 4, 6, 6, 6, 6]);
        wrong[at] ^= 1;
        answer(port, &wrong);
    }
    net.send(&packet_from([10, 9, 8, 9], udp(PC, PC_ADDRESS, (53, port), &names_answer(&asked, 0x8183, 0, &[]))));
    // The record is one byte too short for its two bytes that lead to the rest of the name.
    let mut short = mx.clone();
    short[11] = 8;
    answer(port, &names_answer(&asked, 0x8580, 1, &short[..short.len() - 1]));
    pc.wait("chess.example  9 s  MX  10  (this makes no sense)\nfrom 10.9.8.1, who is responsible for it, after ");
    pc.wait("pwny> ");
    // The first question gets lost.
    pc.send("dig chess.example type15\r");
    question(&mut pc);
    let (port, asked, ..) = question(&mut pc);
    answer(port, &names_answer(&asked, 0x8180, 1, &mx));
    pc.wait("chess.example  9 s  MX  10 mail.chess.example\nfrom 10.9.8.1, after ");
    pc.wait("pwny> ");
    for (order, wanted, flags, says) in [
        ("dig chess.example", "chess.example. 1", 0x8180, "there is no record of this kind\nfrom "),
        ("dig 10.1.2.3", "3.2.1.10.in-addr.arpa. 12", 0x8183, "there is no such name\nfrom "),
        ("dig . ns", " 2", 0x8182, "the server has a problem with this name\nfrom "),
        ("dig chess.example TXT @10.9.8.1", "chess.example. 16", 0x8185, "the server doesn't want to answer\nfrom "),
    ] {
        pc.send(&format!("{order}\r"));
        let (port, asked, what, _) = question(&mut pc);
        assert_eq!(what, wanted);
        answer(port, &names_answer(&asked, flags, 0, &[]));
        pc.wait(says);
        pc.wait("pwny> ");
    }
    // Too long for a packet. Over a connection, the answer comes in pieces.
    pc.send("dig chess.example txt\r");
    let (port, asked, ..) = question(&mut pc);
    answer(port, &names_answer(&asked, 0x8380, 0, &[]));
    let mut peer = Peer::accept(&net, &mut pc, 53, 1);
    // Up to the first data, which the PC has to send as a whole.
    let hear = |pc: &mut Pc, peer: &mut Peer| loop {
        let heard = peer.hear(pc);
        if !heard.data.is_empty() {
            peer.wanted = peer.wanted.wrapping_add(heard.data.len() as u32);
            return heard.data;
        }
    };
    let heard = hear(&mut pc, &mut peer);
    assert_eq!(heard[2..], asked);
    let text = [&[0xc0, 12, 0, 16, 0, 1, 0, 0, 0, 9, 0, 101, 100][..], &[b'k'; 100]].concat();
    let data = names_answer(&heard[2..], 0x8180, 30, &text.repeat(30));
    let data = [&(data.len() as u16).to_be_bytes()[..], &data].concat();
    peer.send(0, &data[..1]);
    peer.send(0, &data[1..1300]);
    peer.send(0, &data[1300..2600]);
    peer.send(0, &data[2600..]);
    let line = format!("chess.example  9 s  TXT  \"{}\"\n", "k".repeat(100));
    pc.wait(&line.repeat(30));
    pc.wait(", over a connection\npwny> ");
    // Complaints, silence, and Escape
    pc.send("dig chess.example\r");
    for _ in 0..3 {
        let frame = question(&mut pc).3;
        net.send(&complaint(3, 3, 0, &frame));
        pc.wait("10.9.8.1 says: nobody listens at that port\n");
    }
    pc.wait("nobody answers\npwny> ");
    pc.send("dig chess.example\r");
    question(&mut pc);
    pc.send("\x1b");
    pc.wait("stopped\npwny> ");
    for (order, says) in [
        ("dig", "it goes like this: dig NAME"),
        ("dig a.example a mx", "it goes like this: dig NAME"),
        ("dig a.example knight", "`knight` is no kind of record"),
        ("dig a.example type65536", "is no kind of record"),
        ("dig two..dots", "this isn't a name"),
        ("whois", "it goes like this: whois NAME"),
        ("whois a.example b", "it goes like this: whois NAME"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(says);
        pc.wait("pwny> ");
    }

    // `whois` goes from server to server. Only what the first one says isn't shown, and a web page or another port is no server.
    pc.send("whois chess.example\r");
    for (server, says, shown) in [
        ("whois.iana.org.", "domain: EXAMPLE\r\nrefer:   whois.rook.example\r\n", ""),
        ("whois.rook.example.", "Registrar WHOIS Server: https://rook.example\r\nReferralServer: whois://a.example:4343\r\n  Registrar WHOIS Server: Whois.Queen.example", "---- whois.rook.example\n"),
        ("whois.queen.example.", "Owner: \x07a queen\0\r\nWHOIS Server: whois.queen.example\r\n", "---- whois.queen.example\nOwner: ?a queen?\n"),
    ] {
        let (port, asked, what, _) = question(&mut pc);
        assert_eq!(what, format!("{server} 1"));
        answer(port, &names_answer(&asked, 0x8180, 1, &[&[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 99, 0, 4][..], &OUR_ADDRESS].concat()));
        let mut peer = Peer::accept(&net, &mut pc, 43, 1000);
        let mut heard = Vec::new();
        while !heard.ends_with(b"\r\n") {
            heard.extend(hear(&mut pc, &mut peer));
        }
        assert_eq!(heard, b"chess.example\r\n");
        peer.send(END, says.as_bytes());
        while peer.hear(&mut pc).says & END == 0 {}
        peer.wanted = peer.wanted.wrapping_add(1);
        peer.send(0, &[]);
        pc.wait(shown);
    }
    pc.wait("WHOIS Server: whois.queen.example\npwny> ");
    assert!(!pc.got.contains("domain: EXAMPLE") && !pc.got.contains("6.6.6.6"));
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// `sniff`: what passes by on the screen and in a file, with filters, and what is meant for somebody else.
#[test]
fn sniffs_frames() {
    let image = build("net_sniff", OS);
    let (disk, _) = disk_with_file(&image, 10);
    let net = Net::new(&image);
    let drive = format!("format=raw,index=2,file={disk}");
    let mut pc = Pc::start(&image, &[IMITATED, CABLE, &["-drive", &drive]].concat());
    pc.wait("pwny> ");
    net.give_address(&mut pc);
    net.ask_for_pc(&mut pc);
    let ping = |number: u8, bytes: usize| packet(PC, PC_ADDRESS, 1, &icmp([&[8, 0, 0, 0, 0, 1, 0, number][..], &vec![number; bytes]].concat()));
    let message = |port: u16, text: &[u8]| udp(PC, PC_ADDRESS, (50000, port), text);

    // Both directions, and nothing that the filter doesn't want.
    pc.send("sniff icmp and not from 10.9.8.9 or udp port 50001\r");
    pc.wait("Escape ends it\n");
    net.send(&message(50002, b"no"));
    net.send(&packet_from([10, 9, 8, 9], ping(1, 5)));
    net.send(&ping(2, 5));
    pc.wait("  10.9.8.1 > 10.9.8.77  ICMP  ping 2, 5 bytes\n");
    pc.wait("  10.9.8.77 > 10.9.8.1  ICMP  answer to ping 2, 5 bytes\n");
    net.send(&message(50001, b"yes"));
    pc.wait("  10.9.8.1:50000 > 10.9.8.77:50001  UDP  3 bytes\n");
    pc.send("\x1b");
    pc.wait("stopped\n3 frames\npwny> ");
    assert!(!pc.got.contains("50002") && !pc.got.contains("10.9.8.9 >"));

    // For somebody else, which only `--others` hears. Until then it doesn't even reach the card's memory.
    let mut foreign = message(50001, b"secret");
    foreign[..6].copy_from_slice(&[2, 0, 0, 0, 0, 9]);
    pc.send("sniff --count 1 --bytes udp\r");
    pc.wait("Escape ends it\n");
    net.send(&foreign);
    net.send(&message(50001, b"for the PC"));
    pc.wait("UDP  10 bytes\n    0000  52 54 00 12 34 56 02 00 00 00 00 01 08 00 45 00  RT..4V........E.\n");
    pc.wait("1 frame\npwny> ");
    pc.send("sniff --others --count 1 udp\r");
    pc.wait("Escape ends it\n");
    net.send(&foreign);
    pc.wait("UDP  6 bytes\n1 frame\npwny> ");

    // A file, which has to have every frame exactly as it was. More of them than one block of the disk has room for.
    pc.send("sniff icmp > pings.pcap\r");
    pc.wait("Escape ends it\n");
    let mut frames = Vec::new();
    for number in 0..40 {
        let ask = ping(number, 14 + 33 * usize::from(number));
        net.send(&ask);
        let answer = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 1 && f[34] == 0 && f[41] == number);
        frames.extend([ask, answer]);
    }
    pc.send("\x1b");
    pc.wait("/pings.pcap: 80 frames\npwny> ");
    // Ctrl+C saves nothing.
    pc.send("sniff > nothing\r");
    pc.wait("Escape ends it\n");
    pc.send("\x03");
    pc.wait("nothing was saved\npwny> ");

    // While another command runs
    pc.send("sniff icmp while ping 10.9.8.1 1\r");
    let ask = net.wait(&mut pc, |f| f[12..14] == [8, 0] && f[23] == 1 && f[34] == 8);
    let mut data = ask[34..].to_vec();
    data[0] = 0;
    net.send(&packet(PC, PC_ADDRESS, 1, &icmp(data)));
    pc.wait("1 sent, 1 answered");
    pc.wait("  10.9.8.77 > 10.9.8.1  ICMP  ping 1, 56 bytes\n");
    pc.wait("  10.9.8.1 > 10.9.8.77  ICMP  answer to ping 1, 56 bytes\n2 frames\npwny> ");

    for (order, says) in [
        ("sniff knight", "`knight` is no filter"),
        ("sniff tcp or", "something is missing"),
        ("sniff or tcp", "something is missing"),
        ("sniff host", "something is missing"),
        ("sniff port 70000", "isn't a port"),
        ("sniff --count 0", "it goes like this: sniff --count 10"),
        ("sniff > /", "this is a folder"),
        ("sniff < large", "only saves them"),
        ("sniff while sniff", "one `sniff` is enough"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(says);
        pc.wait("pwny> ");
    }
    pc.send("test\r");
    pc.wait("taken and given back");
    drop(pc);
    assert!(files_tool(&["check", &disk]).starts_with("no mistakes: 2 files and folders"));
    let to = image.with_file_name("got");
    let _ = std::fs::remove_file(&to);
    files_tool(&["get", &disk, "/pings.pcap", to.to_str().unwrap()]);
    let file = std::fs::read(&to).unwrap();
    assert_eq!(file[..24], [0xd4, 0xc3, 0xb2, 0xa1, 2, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0, 0, 1, 0, 0, 0]);
    let mut at = 24;
    let mut before = 0;
    for frame in &frames {
        let number = |i: usize| u64::from(u32::from_le_bytes(file[at + i..at + i + 4].try_into().unwrap()));
        let time = number(0) * 1_000_000 + number(4);
        assert!(time >= before && number(4) < 1_000_000);
        before = time;
        // The card fills up short frames from the PC to 60 bytes, but only after they were noted.
        let whole = 14 + usize::from(u16::from_be_bytes([frame[16], frame[17]]));
        let bytes = number(8) as usize;
        assert!(bytes == number(12) as usize && bytes >= whole);
        let short = bytes.min(frame.len());
        assert!(file[at + 16..at + 16 + short] == frame[..short], "a wrong byte");
        at += 16 + bytes;
    }
    assert_eq!(at, file.len());
}

/// `scan`: computers and ports that answer at once, only the second time, wrongly or never. Outside of the network nothing is sent without a yes.
#[test]
fn scans_computers_and_ports() {
    use std::time::{Duration, Instant};
    let image = build("net_scan", OS);
    let net = Net::new(&image);
    let mut pc = Pc::start(&image, &[IMITATED, CABLE].concat());
    pc.wait("pwny> ");
    net.give_address(&mut pc);
    net.ask_for_pc(&mut pc);
    let is_wish = |f: &[u8]| Segment::read(f).is_some_and(|s| s.says == START);
    // Everything that comes until nothing has come for a while.
    let hear_all = |quiet: u64, act: &mut dyn FnMut(&[u8])| {
        let mut last = Instant::now();
        while last.elapsed() < Duration::from_millis(quiet) {
            if let Some(frame) = net.receive() {
                last = Instant::now();
                act(&frame);
            }
        }
    };

    // Computers. We answer at once, and 10.9.8.200 only the second time.
    let mut asked = [0; 256];
    let start = Instant::now();
    let mut end = start;
    pc.send("scan\r");
    hear_all(2500, &mut |f| {
        if f[12..14] != [8, 6] || f[20..22] != [0, 1] {
            return;
        }
        assert_eq!((&f[..6], &f[28..32], &f[38..41]), (&ALL[..], &PC_ADDRESS[..], &[10, 9, 8][..]));
        let who = f[41];
        asked[usize::from(who)] += 1;
        end = Instant::now();
        if who == 1 || who == 200 && asked[200] == 2 {
            let mac = [2, 0, 0, 0, 0, who];
            let mut answer = [&PC[..], &mac, &[8, 6, 0, 1, 8, 0, 6, 4, 0, 2], &mac, &[10, 9, 8, who], &PC, &PC_ADDRESS].concat();
            answer.resize(60, 0);
            net.send(&answer);
        }
    });
    pc.wait("looking for computers at 253 addresses");
    pc.wait("10.9.8.1         02:00:00:00:00:01  the gateway  knows names\n");
    pc.wait("10.9.8.77        52:54:00:12:34:56  this PC\n");
    pc.wait("10.9.8.200       02:00:00:00:00:c8\n253 asked, 2 answered\npwny> ");
    for (who, times) in asked.iter().enumerate() {
        assert_eq!(*times, [2, 1, 0][if [0, 77, 255].contains(&who) { 2 } else { usize::from(who == 1) }], "{who}");
    }
    // 504 questions, at most 200 a second
    assert!(end - start > Duration::from_millis(2400), "too fast: {:?}", end - start);

    // Ports. Each does something else.
    let mut times = [0; 10];
    let mut refused = Vec::new();
    let mut next = 0;
    pc.send("scan 10.9.8.1 20-27,29,29\r");
    hear_all(2500, &mut |f| {
        let Some(s) = Segment::read(f) else { return };
        if s.says & RESET != 0 {
            assert_eq!(s.place, next, "the refusal has to be at the right place");
            refused.push(s.to_port);
            return;
        }
        assert_eq!((s.says, s.data.len()), (START, 0));
        let which = usize::from(s.to_port - 20);
        times[which] += 1;
        let answer = |says: u8, wanted: u32| {
            let peer = Peer { net: &net, ports: (s.to_port, s.port), place: 0, wanted, room: 1000 };
            peer.segment(5000 + u32::from(s.to_port), says, &[], &[])
        };
        let right = s.place.wrapping_add(1);
        next = right;
        match s.to_port {
            22 => net.send(&answer(START | ANSWER, right)),
            23 => net.send(&answer(RESET | ANSWER, right)),
            // Somebody who hasn't seen our message
            24 => net.send(&answer(RESET | ANSWER, right ^ 64)),
            25 => net.send(&packet(PC, PC_ADDRESS, 1, &icmp([&[3, 13, 0, 0, 0, 0, 0, 0][..], &f[14..42]].concat()))),
            26 if times[which] == 2 => net.send(&answer(START | ANSWER, right)),
            // A wrong checksum
            27 => {
                let mut broken = answer(START | ANSWER, right);
                broken[48] ^= 1;
                net.send(&broken);
            }
            // From somebody else
            29 => net.send(&packet_from([10, 9, 8, 9], answer(START | ANSWER, right))),
            _ => {}
        }
    });
    pc.wait("asking 9 ports of 10.9.8.1, at most 200 a second");
    pc.wait("\n   22  open  a shell (SSH)\n   26  open  \n9 ports asked: 2 open, 1 closed, 1 blocked, 5 silent\npwny> ");
    assert_eq!(times, [2, 2, 1, 1, 2, 1, 2, 2, 0, 2]);
    assert!(refused.contains(&22) && refused.contains(&26));

    // Outside: only after a yes, and slowly, whatever speed was wanted.
    for answer in ["no\r", "\r", "yes please\r", "\x1b", "\x04"] {
        pc.send("scan 1.2.3.4 80\r");
        pc.wait("yes or no: ");
        pc.send(answer);
        pc.wait("nothing was sent there\npwny> ");
    }
    hear_all(500, &mut |f| assert!(f[12..14] != [8, 0] || f[30..34] != [1, 2, 3, 4], "something was sent"));
    pc.send("scan --speed 1000 1.2.3.4 1-30\r");
    pc.wait("yes or no: ");
    pc.send("yes\r");
    pc.wait("asking 30 ports of 1.2.3.4, at most 20 a second");
    let first = net.wait(&mut pc, is_wish);
    assert_eq!((&first[..6], &first[30..34]), (&US[..], &[1, 2, 3, 4][..]));
    let start = Instant::now();
    for _ in 1..30 {
        net.wait(&mut pc, is_wish);
    }
    assert!(start.elapsed() > Duration::from_millis(1300), "too fast: {:?}", start.elapsed());
    pc.send("\x1b");
    pc.wait("stopped\n30 ports asked: 0 open, 0 closed, 0 blocked, 30 silent\npwny> ");

    // Our own ports, more than one answer at a time
    pc.send("scan --speed 1000 localhost 1-500\r");
    pc.wait("500 ports asked: 0 open, 500 closed, 0 blocked, 0 silent\npwny> ");
    for (order, says) in [
        ("scan 10.9.9.0/24", "only your own network"),
        ("scan 10.0.0.0/8", "only your own network"),
        ("scan 10.9.8.0/33", "it goes like this: scan 10.0.2.0/24"),
        ("scan 10.9.8.0/24 80", "ports only work with one computer"),
        ("scan 10.9.8.1 0", "these aren't ports"),
        ("scan 10.9.8.1 9-7", "these aren't ports"),
        ("scan 10.9.8.1 80,", "these aren't ports"),
        ("scan 10.9.8.1 65536", "these aren't ports"),
        ("scan --speed 0", "From 1 to 1000"),
        ("scan 10.9.8.1 1 2", "it goes like this"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(says);
        pc.wait("pwny> ");
    }
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// `arp`, `route` and `connections`: who is nearby, which way leads to somebody, and who is connected.
#[test]
fn knows_its_place() {
    let (net, mut pc) = online("net_place");
    // A question from somebody nearby, who tells us their card with it.
    let tell = |who: u8, mac: [u8; 6]| {
        let mut ask = [&ALL[..], &mac, &[8, 6, 0, 1, 8, 0, 6, 4, 0, 1], &mac, &[10, 9, 8, who], &[0; 6], &PC_ADDRESS].concat();
        ask.resize(60, 0);
        net.send(&ask);
    };
    let is_question = |who: u8| move |f: &[u8]| f[12..14] == [8, 6] && f[20..22] == [0, 1] && f[38..42] == [10, 9, 8, who];
    pc.send("arp\r");
    pc.wait("we know no cards yet");
    pc.send("connections\r");
    pc.wait("no connections\npwny> ");
    pc.send("route\r");
    pc.wait("to 10.9.8.0/24: directly, from 10.9.8.77\nto everybody else: through 10.9.8.1\npwny> ");

    // The gateway stays, whoever else comes. The others make room for new ones.
    net.ask_for_pc(&mut pc);
    for who in 100..200 {
        tell(who, [2, 0, 0, 0, 0, who]);
        net.wait(&mut pc, |f| f[12..14] == [8, 6] && f[20..22] == [0, 2] && f[41] == who);
    }
    pc.send("arp\r");
    pc.wait("10.9.8.1         02:00:00:00:00:01  ");
    pc.wait("the gateway  knows names\n10.9.8.137       02:00:00:00:00:89  ");
    pc.wait("10.9.8.199       02:00:00:00:00:c7  ");
    pc.wait("pwny> ");

    // Asking anew: another card, one that somebody else has too, and nobody.
    pc.send("arp gateway\r");
    net.wait(&mut pc, is_question(1));
    tell(1, [2, 0, 0, 0, 0, 199]);
    pc.wait("10.9.8.1         02:00:00:00:00:c7  ");
    pc.wait("it had another card before: 02:00:00:00:00:01\n    the same card as 10.9.8.199\npwny> ");
    tell(1, US);
    pc.send("arp 10.9.8.150\r");
    for _ in 0..3 {
        net.wait(&mut pc, is_question(150));
    }
    pc.wait("10.9.8.150 doesn't answer\npwny> ");
    for (order, says) in [
        ("arp localhost", "10.9.8.77 is this PC, with 52:54:00:12:34:56\n"),
        ("arp 1.2.3.4", "1.2.3.4 isn't in our network"),
        ("arp 1 2", "it goes like this: arp, arp NAME"),
        ("route 1.2.3.4", "1.2.3.4 is reached through 10.9.8.1, with the card 02:00:00:00:00:01\n"),
        ("route 10.9.8.199", "10.9.8.199 is in our network, with the card 02:00:00:00:00:c7\n"),
        ("route localhost", "10.9.8.77 is this PC\n"),
        ("route 1 2", "it goes like this: route"),
        ("connections 1", "it goes like this: connections"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(says);
        pc.wait("pwny> ");
    }

    // A port that listens, a caller who hasn't confirmed, and a connection that is open.
    pc.send("start web 80\r");
    pc.wait("a page is at port 80\n");
    let caller = Peer { net: &net, ports: (4000, 80), place: 100, wanted: 0, room: 60000 };
    net.send(&caller.segment(100, START, &[], &[]));
    caller.hear(&mut pc);
    pc.send("start fetch 10.9.8.1 7000 /\r");
    let mut peer = Peer::accept(&net, &mut pc, 7000, 1);
    let asked = loop {
        let heard = peer.hear(&mut pc);
        if !heard.data.is_empty() {
            break heard.data.len();
        }
    };
    peer.wanted = peer.wanted.wrapping_add(asked as u32);
    peer.send(0, b"HTTP/1.0 200 OK\r\n");
    peer.hear_answer(&mut pc);
    pc.send("connections\r");
    pc.wait("port 80 listens for web a1\n1 caller not sure yet\n");
    pc.wait("ours  other side");
    pc.wait(&format!("{:5}  {:23}{:13}{asked:11}{:12}  fetch c1\npwny> ", peer.ports.1, "10.9.8.1:7000", "open", 17));
    pc.send("arp --forget\rarp\r");
    pc.wait("all cards are forgotten\n");
    pc.wait("we know no cards yet");
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// `speed` in both directions, once asking and once listening, with others who don't keep to the rules.
#[test]
fn measures_a_line() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::{Duration, Instant};
    let door = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let nic = format!("user,model=e1000,hostfwd=tcp:{door}-:1337");
    let mut pc = Pc::start(&build("net_speed", OS), &[IMITATED, &["-nic", &nic]].concat());
    pc.wait("pwny> ");

    // We listen. For `down` it gets this many bytes, or without end, and after `up` this answer.
    let listen = |hello: &'static str, down: Option<usize>, up: &'static str| {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let run = std::thread::spawn(move || {
            let mut heard = Vec::new();
            loop {
                let (mut line, _) = server.accept().unwrap();
                line.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
                line.write_all(hello.as_bytes()).unwrap();
                let mut reader = BufReader::new(line.try_clone().unwrap());
                let mut wish = String::new();
                let _ = reader.read_line(&mut wish);
                heard.push(wish.clone());
                if wish == "down\n" {
                    let mut left = down.unwrap_or(usize::MAX);
                    while left > 0 {
                        let part = left.min(50_000);
                        if line.write_all(&vec![7; part]).is_err() {
                            break;
                        }
                        left -= part;
                    }
                    if up.is_empty() {
                        return heard;
                    }
                    continue;
                }
                if wish == "up\n" {
                    reader.read_exact(&mut vec![0; 300_000]).unwrap();
                    line.write_all(up.as_bytes()).unwrap();
                    let _ = std::io::copy(&mut reader, &mut std::io::sink());
                }
                return heard;
            }
        });
        (port, run)
    };
    let (port, run) = listen("speed 1\n", Some(1_000_000), "250000 2000\n");
    pc.send(&format!("speed 10.0.2.2 {port}\r"));
    pc.wait("an answer takes ");
    pc.wait("down  1000000 bytes in ");
    pc.wait("up    250000 bytes in 2000 ms, 1.0 Mbit a second\npwny> ");
    assert_eq!(run.join().unwrap(), ["down\n", "up\n"]);
    let (port, run) = listen("speed 1\n", Some(1000), "chess 5\n");
    pc.send(&format!("speed 10.0.2.2 {port}\r"));
    pc.wait("the other side doesn't say how much has arrived\npwny> ");
    run.join().unwrap();
    // Whoever is something else gets nothing.
    let (port, run) = listen("SSH-2.0-chess\r\n", None, "");
    pc.send(&format!("speed 10.0.2.2 {port}\r"));
    pc.wait("somebody is there, but not `speed --listen`\npwny> ");
    assert_eq!(run.join().unwrap(), [""]);
    // Without an end, five seconds are enough. Nobody is there the second time.
    let (port, run) = listen("speed 1\n", None, "");
    pc.send(&format!("speed 10.0.2.2 {port}\r"));
    pc.wait("down  ");
    pc.wait(" bytes in 50");
    pc.wait("pwny> ");
    run.join().unwrap();
    // A page of a web server.
    let port = serve("chess\n".repeat(50_000));
    pc.send(&format!("speed http://10.0.2.2:{port}/\r"));
    pc.wait("down  300000 bytes in ");
    for (order, says) in [
        ("speed", "it goes like this: speed HOST"),
        ("speed localhost 0", "0 isn't a port"),
        ("speed localhost", "the other side refuses it"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(says);
        pc.wait("pwny> ");
    }

    // It listens.
    pc.send("speed --listen\r");
    pc.wait("10.0.2.15 listens at port 1337. Escape ends it\n");
    let call = |wish: &str| {
        let line = TcpStream::connect(door).unwrap();
        line.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        let mut reader = BufReader::new(line.try_clone().unwrap());
        let mut hello = String::new();
        reader.read_line(&mut hello).unwrap();
        assert_eq!(hello, "speed 1\n");
        (&line).write_all(wish.as_bytes()).unwrap();
        (line, reader)
    };
    let (line, mut reader) = call("down\n");
    let (start, mut got, mut bytes) = (Instant::now(), 0, vec![0; 65536]);
    while start.elapsed() < Duration::from_secs(1) {
        got += reader.read(&mut bytes).unwrap();
    }
    assert!(got > 100_000, "only {got} bytes");
    drop((line, reader));
    pc.wait(" took ");
    let (mut line, mut reader) = call("up\n");
    line.write_all(&vec![5; 3_000_000]).unwrap();
    line.shutdown(std::net::Shutdown::Write).unwrap();
    let mut answer = String::new();
    reader.read_line(&mut answer).unwrap();
    assert!(answer.starts_with("3000000 ") && answer.ends_with('\n'), "{answer}");
    drop((line, reader));
    pc.wait(" sent 3000000 bytes in ");
    let _nonsense = call("chess\n");
    pc.wait(" wants nothing that we know\n");
    let _silent = call("");
    pc.send("\x1b");
    pc.wait("stopped\n");
    pc.wait("pwny> ");
    pc.send("test\r");
    pc.wait("taken and given back");
}

/// `serve`: files, folders and whatever is wrong, for many at once, and never anything outside of the folder.
#[test]
fn serves_a_folder() {
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    let image = build("net_serve", OS);
    let dir = image.parent().unwrap();
    let from = dir.join("from");
    let write = |name: &str, bytes: &[u8]| {
        let path = from.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    let large: Vec<u8> = (0..1_000_001u32).map(|i| (i * 167 ^ i >> 8) as u8).collect();
    write("secret", b"checkmate");
    write("pages/large.bin", &large);
    write("pages/empty.txt", b"");
    write("pages/a <b> & c/50%.txt", b"half");
    write("pages/site/index.html", b"<h1>Site</h1>");
    for i in 0..200 {
        write(&format!("pages/many/{i:03}.txt"), b"x");
    }
    let disk = dir.join("files.img");
    let disk = disk.to_str().unwrap();
    files_tool(&["make", disk, "8", from.to_str().unwrap()]);
    let door = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let nic = format!("user,model=e1000,hostfwd=tcp:{door}-:80");
    let drive = format!("format=raw,index=2,file={disk}");
    let mut pc = Pc::start(&image, &[IMITATED, &["-nic", &nic, "-drive", &drive]].concat());
    pc.wait("pwny> ");
    for (order, says) in [
        ("serve", "it goes like this: serve FOLDER"),
        ("serve nothing", "nothing: there is nothing with this name"),
        ("serve secret", "secret: this is a file, not a folder"),
        ("serve pages 0", "0 isn't a port"),
    ] {
        pc.send(&format!("{order}\r"));
        pc.wait(says);
        pc.wait("pwny> ");
    }
    pc.send("cd pages\r");
    pc.wait("pwny /pages> ");
    pc.send("serve .\r");
    pc.wait("everybody who can reach this PC can read /pages at http://10.0.2.15/\n");

    let call = || {
        let line = TcpStream::connect(door).unwrap();
        line.set_read_timeout(Some(std::time::Duration::from_secs(40))).unwrap();
        line
    };
    let ask = |question: &str| {
        let mut line = call();
        line.write_all(question.as_bytes()).unwrap();
        let mut answer = Vec::new();
        line.read_to_end(&mut answer).unwrap();
        let end = answer.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        (String::from_utf8(answer[..end].to_vec()).unwrap(), answer[end..].to_vec())
    };
    let get = |path: &str| ask(&format!("GET {path} HTTP/1.1\r\nHost: chess\r\n\r\n"));

    // Files
    let (header, page) = get("/large.bin");
    assert!(header.starts_with("HTTP/1.1 200 OK\r\n") && header.contains("\r\nContent-Length: 1000001\r\n"), "{header}");
    assert!(page == large, "a wrong byte");
    pc.wait("10.0.2.2  200  /large.bin  1000001 bytes\n");
    let (header, page) = get("/empty.txt");
    assert!(header.contains("Content-Type: text/plain") && header.contains("Content-Length: 0\r\n") && page.is_empty(), "{header}");
    let (header, page) = ask("HEAD /large.bin HTTP/1.0\r\n\r\n");
    assert!(header.contains("Content-Length: 1000001\r\n") && page.is_empty(), "{header}");
    assert_eq!(get("/site/").1, b"<h1>Site</h1>");
    // Folders
    let (header, _) = get("/a%20%3Cb%3E%20%26%20c");
    assert!(header.starts_with("HTTP/1.1 301 ") && header.contains("\r\nLocation: /a%20%3Cb%3E%20%26%20c/\r\n"), "{header}");
    let page = String::from_utf8(get("/a%20%3Cb%3E%20%26%20c/").1).unwrap();
    assert!(page.contains("<h1>/a &lt;b&gt; &amp; c</h1>") && page.contains("<a href=\"50%25.txt\">50%.txt</a><td>4<td>20"), "{page}");
    assert_eq!(get("/a%20%3Cb%3E%20%26%20c/50%25.txt").1, b"half");
    let page = String::from_utf8(get("/many/").1).unwrap();
    let places: Vec<_> = (0..200).map(|i| page.find(&format!("<a href=\"{i:03}.txt\">")).unwrap()).collect();
    assert!(places.is_sorted() && page.ends_with("</table>\r\n"), "{page}");
    // What isn't there, and what nobody may have
    for (path, status) in [
        ("/nothing", 404), ("/large.bin/", 404), ("/large.bin/x", 404), ("/../secret", 404), ("/%2e%2e/secret", 404), ("/..%2Fsecret", 404),
        ("/site/../../secret", 404), ("/pages/large.bin", 404), ("/%zz", 400), ("secret", 400),
    ] {
        let (header, page) = get(path);
        assert!(header.starts_with(&format!("HTTP/1.1 {status} ")), "{path}: {header}");
        assert!(!String::from_utf8_lossy(&page).contains("checkmate"), "{path}");
    }
    let (header, _) = ask("POST / HTTP/1.1\r\nHost: chess\r\nContent-Length: 5\r\n\r\nhello");
    assert!(header.starts_with("HTTP/1.1 405 ") && header.contains("Allow: GET, HEAD"), "{header}");
    assert!(ask("\x16\x03\x01\x02").0.starts_with("HTTP/1.1 400 "));

    // Eight at once, while others say nothing, take nothing, or leave in the middle.
    let silent = call();
    let mut lazy = call();
    lazy.write_all(b"GET /large.bin HTTP/1.0\r\n\r\n").unwrap();
    let mut gone = call();
    gone.write_all(b"GET /large.bin HTTP/1.0\r\n\r\n").unwrap();
    gone.read_exact(&mut [0; 100]).unwrap();
    drop(gone);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| assert!(get("/large.bin").1 == large, "a wrong byte"));
        }
    });
    // Our end comes after the whole question here, which is fine.
    let mut line = call();
    line.write_all(b"GET /site/index.html HTTP/1.0\r\n\r\n").unwrap();
    line.shutdown(Shutdown::Write).unwrap();
    let mut answer = String::new();
    line.read_to_string(&mut answer).unwrap();
    assert!(answer.ends_with("<h1>Site</h1>"), "{answer}");

    pc.send("\x1b");
    pc.wait("stopped\npwny /pages> ");
    // Whoever was still there hears that it's over.
    let mut rest = Vec::new();
    let _ = lazy.read_to_end(&mut rest);
    assert_eq!((&silent).read(&mut [0; 10]).unwrap_or(0), 0);
    // Nobody listens any more, and what is left belongs to nobody. It only rests, or the other side hasn't hung up yet.
    let before = pc.got.len();
    pc.send("connections\r");
    pc.wait("pwny /pages> ");
    let shown = &pc.got[before..];
    assert!(!shown.contains("listens for") && !shown.contains("the system"), "{shown}");
    assert!(shown.lines().filter(|l| l.contains("10.0.2.2:")).all(|l| l.ends_with("  nobody")), "{shown}");
    // Nothing is left of all that.
    pc.send("test\r");
    pc.wait("taken and given back");
}
