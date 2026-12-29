//! Records about names on Linux: every kind that `dig` knows, as text, and damaged ones. See `tests/names/records.pwny`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn program() -> PathBuf {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("names_records");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/names/records.pwny");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    program
}

fn run(program: &Path, first: u8, answer: &[u8]) -> String {
    // What damaged ones look like doesn't matter, and it's a lot.
    let shows = if first == 0 { Stdio::piped() } else { Stdio::null() };
    let mut child =
        Command::new(program).stdin(Stdio::piped()).stdout(shows).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(&[&[first], answer].concat()).unwrap();
    let out = child.wait_with_output().unwrap();
    let says = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{first}: {says}{} {}", String::from_utf8_lossy(&out.stderr), out.status);
    says
}

fn wire(name: &str) -> Vec<u8> {
    let parts = name.split('.').filter(|p| !p.is_empty()).flat_map(|p| [&[p.len() as u8], p.as_bytes()].concat());
    parts.chain([0]).collect()
}

/// All of them belong to `a.example`, whose name is only written once.
fn records() -> Vec<(u16, Vec<u8>, &'static str)> {
    let join = |parts: &[&[u8]]| parts.concat();
    let long = |text: &str| -> Vec<u8> { text.split(' ').flat_map(|p| u16::from_str_radix(p, 16).unwrap().to_be_bytes()).collect() };
    vec![
        (1, vec![1, 2, 3, 255], "A  1.2.3.255"),
        (1, vec![1, 2, 3], "A   (this makes no sense)"),
        (28, long("2001 db8 0 0 1 0 0 1"), "AAAA  2001:db8::1:0:0:1"),
        (28, long("0 0 0 0 0 0 0 1"), "AAAA  ::1"),
        (28, long("fe80 0 0 0 0 0 0 0"), "AAAA  fe80::"),
        (28, long("0 0 0 0 0 0 0 0"), "AAAA  ::"),
        (28, long("1 0 2 3 4 5 6 abcd"), "AAAA  1:0:2:3:4:5:6:abcd"),
        (28, long("0 0 1 0 0 0 2 3"), "AAAA  0:0:1::2:3"),
        (2, wire("ns.example"), "NS  ns.example"),
        (5, vec![0xc0, 14], "CNAME  example"),
        (5, vec![1, b'b', 0xc0, 12], "CNAME  b.a.example"),
        // One that leads to the back, and one that is shorter than the record
        (12, vec![0xff, 0xff], "PTR   (this makes no sense)"),
        (12, vec![0, 0], "PTR  . (this makes no sense)"),
        (12, vec![3, b'a', b'.', 7, 0], "PTR  a\\.?"),
        (15, join(&[&[0, 10], &wire("Mail.example")]), "MX  10 mail.example"),
        (15, vec![0], "MX   (this makes no sense)"),
        (16, b"\x05v=\"1\"\x00\x03\\\n\xff".to_vec(), "TXT  \"v=\\\"1\\\"\" \"\" \"\\\\??\""),
        (16, b"\x05abc".to_vec(), "TXT   (this makes no sense)"),
        (6, join(&[&wire("ns"), &wire("me.ns"), &[0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 255, 255, 255, 255]]), "SOA  ns me.ns 1 2 3 4 4294967295"),
        (33, join(&[&[0, 1, 0, 2, 0x1f, 0x90], &wire("s")]), "SRV  1 2 8080 s"),
        (13, b"\x03x86\x05chess".to_vec(), "HINFO  \"x86\" \"chess\""),
        (35, join(&[&[0, 1, 0, 2], b"\x01u\x03sip\x00", &[0]]), "NAPTR  1 2 \"u\" \"sip\" \"\" ."),
        (257, b"\x00\x05issueca.example".to_vec(), "CAA  0 issue \"ca.example\""),
        (257, b"\x00\xffissue".to_vec(), "CAA   (this makes no sense)"),
        (43, vec![1, 2, 13, 2, 0xab, 0xcd], "DS  258 13 2 abcd"),
        (48, b"\x01\x00\x03\x0dchess".to_vec(), "DNSKEY  256 3 13 Y2hlc3M="),
        (48, b"\x01\x00\x03\x0dking".to_vec(), "DNSKEY  256 3 13 a2luZw=="),
        (52, vec![3, 1, 1, 0xff], "TLSA  3 1 1 ff"),
        (44, vec![4, 2, 0x0a], "SSHFP  4 2 0a"),
        (46, join(&[&[0, 1, 13, 2, 0, 0, 0, 60, 0, 0, 0, 9, 0, 0, 0, 7, 0, 5], &wire("s"), b"abc"]), "RRSIG  A 13 2 60 from <7> to <9> 5 s YWJj"),
        (47, join(&[&wire("b"), &[0, 1, 0x40, 1, 1, 0x40]]), "NSEC  b A CAA"),
        (47, join(&[&wire("b"), &[0, 33, 0x40]]), "NSEC  b (this makes no sense)"),
        (65, join(&[&[0, 1, 0], &[0, 1, 0, 6], b"\x02h2\x02h3", &[0, 3, 0, 2, 1, 187, 0, 4, 0, 4, 1, 2, 3, 4, 0, 9, 0, 1, 7]]), "HTTPS  1 . alpn=\"h2\" \"h3\" port=443 addresses=1.2.3.4 key9=07"),
        (64, vec![0, 1, 0, 0, 1, 0, 9, 1], "SVCB  1 . (this makes no sense)"),
        (1234, vec![1, 0xfe], "TYPE1234  \\# 2 01fe"),
        (1235, vec![], "TYPE1235  \\# 0"),
    ]
}

/// The first record has the name itself, and all others lead to it.
fn answer(records: &[(u16, Vec<u8>, &str)], counts: [u16; 3]) -> Vec<u8> {
    let mut all = vec![0, 0, 0x81, 0x80, 0, 0];
    counts.iter().for_each(|c| all.extend(c.to_be_bytes()));
    for (i, (kind, data, _)) in records.iter().enumerate() {
        all.extend(if i == 0 { wire("A.example") } else { vec![0xc0, 12] });
        all.extend(kind.to_be_bytes());
        all.extend([0, 1, 0, 0, 1, 0]);
        all.extend((data.len() as u16).to_be_bytes());
        all.extend(data);
    }
    all
}

#[test]
fn shows_records_and_survives_damage() {
    let program = program();
    let records = records();
    let count = records.len() as u16;
    let all = answer(&records, [count, 0, 0]);
    let right: String = records.iter().map(|r| format!("a.example  256 s  {}\n", r.2)).collect();
    assert_eq!(run(&program, 0, &all), right);
    // In three parts, with one that is only about the packet. Then more records than there are.
    let some = [records[0].clone(), records[8].clone(), (41, vec![], ""), records[3].clone()];
    let says = "a.example  256 s  A  1.2.3.255\nwho is responsible:\na.example  256 s  NS  ns.example\nalso:\na.example  256 s  AAAA  ::1\n";
    assert_eq!(run(&program, 0, &answer(&some, [1, 1, 2])), says);
    assert_eq!(run(&program, 0, &answer(&some[..1], [2, 0, 0])), "a.example  256 s  A  1.2.3.255\nbroken\n");

    // Every kind alone, so that most of the damage hits it, and all together. Four at a time.
    let mut jobs: Vec<Vec<u8>> = records.iter().map(|r| answer(&[records[0].clone(), r.clone()], [2, 0, 0])).collect();
    jobs.push(all);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { break };
                run(&program, i as u8 + 1, job);
            });
        }
    });
}
