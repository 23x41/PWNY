//! Two PCs with a bad line in between, see `tests/pc/line.rs`.

mod pc;

use pc::line::{cable, Bad, Line, ADDRESSES};
use pc::{build, Pc, IMITATED};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

fn files_tool(arguments: &[&std::ffi::OsStr]) {
    let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/os/files.py");
    let out = std::process::Command::new("python3").arg(tool).args(arguments).output().unwrap();
    assert!(out.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// 10 MB arrive undamaged, whatever the line does, and 2 MB the other way at the same time. One also shows a folder to the other.
#[test]
fn downloads_through_a_bad_line() {
    let images = [build("line_a", "os/pwnslopsy.pwny"), build("line_b", "os/pwnslopsy.pwny")];
    let bad = Bad {
        lost: 20,
        doubled: 20,
        damaged: 5,
        mixed: 100,
        late: Duration::from_millis(5),
        delay: Duration::from_millis(1),
        seed: std::env::var("PWNY_LINE_SEED").ok().map_or(64, |s| s.parse().unwrap()),
    };
    let line = Line::new([&images[0], &images[1]], bad);
    // Each has a disk for files, and the first one a file that the other wants.
    let from = images[0].with_file_name("from");
    std::fs::create_dir_all(&from).unwrap();
    let page: Vec<u8> = (0..300_000u32).map(|i| (i * 167 ^ i >> 8) as u8).collect();
    std::fs::write(from.join("page.bin"), &page).unwrap();
    let disks = [0, 1].map(|which| images[which].with_file_name("files.img"));
    files_tool(&["make".as_ref(), disks[0].as_os_str(), "8".as_ref(), from.as_os_str()]);
    files_tool(&["make".as_ref(), disks[1].as_os_str(), "8".as_ref()]);
    let mut pcs = [0, 1].map(|which| {
        let cable = cable(which);
        let drive = format!("format=raw,index=2,file={}", disks[which].display());
        let cable = cable.iter().map(|s| s.as_str()).chain(["-drive", &drive]);
        let options: Vec<&str> = IMITATED.iter().copied().chain(cable).collect();
        Pc::start(&images[which], &options)
    });
    for (which, pc) in pcs.iter_mut().enumerate() {
        pc.wait("pwny> ");
        pc.send("start web 80\r");
        pc.wait("a page is at port 80\n");
        // Its questions for an address can get lost, too.
        while !pc.got.contains(&format!("address {},", ADDRESSES[which])) {
            pc.send("net\r");
            pc.wait("frames received");
            pc.wait("pwny> ");
            std::thread::sleep(Duration::from_millis(200));
        }
    }
    let sum = |bytes: usize| {
        let data: Vec<u8> = (0..bytes).map(|i| (i * 167 ^ i >> 8) as u8).collect();
        let file = images[0].with_file_name("sum");
        std::fs::write(&file, data).unwrap();
        let sum = std::process::Command::new("sha256sum").arg(&file).output().unwrap();
        String::from_utf8_lossy(&sum.stdout[..64]).into_owned()
    };
    let jobs = [(1, 10_000_000), (0, 2_000_000)];
    for (which, bytes) in jobs {
        pcs[which].send(&format!("start fetch {} 80 /bytes/{bytes}\r", ADDRESSES[1 - which]));
    }
    for (which, bytes) in jobs {
        pcs[which].wait_up_to(&format!("{bytes} bytes in "), 240);
        pcs[which].wait(" ms\n");
        let took = pcs[which].got.rsplit_once(" bytes in ").unwrap().1.lines().next().unwrap().to_string();
        println!("{bytes} bytes in {took}");
        pcs[which].wait(&sum(bytes));
    }
    // `speed` measures the same line, first in one direction and then in the other.
    pcs[0].send("speed --listen\r");
    pcs[0].wait("listens at port 1337");
    pcs[1].send(&format!("speed {}\r", ADDRESSES[0]));
    for text in ["an answer takes ", "down  ", " a second\n", "up    ", " a second\n"] {
        pcs[1].wait_up_to(text, 60);
    }
    pcs[0].wait(" took ");
    pcs[0].wait(" sent ");
    pcs[0].send("\x1b");
    pcs[0].wait("stopped\n");
    // The first one shows its files, and the other saves one of them. Port 80 is taken by `web`.
    pcs[0].send("serve / 8000\r");
    pcs[0].wait(&format!("can read / at http://{}:8000/\n", ADDRESSES[0]));
    pcs[1].send(&format!("get {}:8000\r", ADDRESSES[0]));
    pcs[1].wait_up_to("<a href=\"page.bin\">page.bin</a><td>300000<td>", 60);
    pcs[1].wait("pwny> ");
    pcs[1].send(&format!("get {}:8000/page.bin /\r", ADDRESSES[0]));
    pcs[1].wait_up_to("/page.bin: 300000 bytes in ", 60);
    pcs[0].wait("  200  /page.bin  300000 bytes\n");
    pcs[0].send("\x1b");
    pcs[0].wait("stopped\n");
    // The line has really done all of it.
    println!("{:?}", line.count);
    let count = &line.count;
    let frames = count.frames.load(Relaxed);
    assert!(frames > 9000, "only {frames} frames");
    for (what, amount, least) in [
        ("lost", &count.lost, 100),
        ("doubled", &count.doubled, 100),
        ("damaged", &count.damaged, 20),
        ("overtaken", &count.overtaken, 100),
    ] {
        let amount = amount.load(Relaxed);
        assert!(amount >= least, "only {amount} frames were {what}");
    }
    for pc in &mut pcs {
        pc.send("test\r");
        pc.wait("20000 times a piece taken or given back");
    }
    drop(pcs);
    let got = from.with_file_name("got");
    let _ = std::fs::remove_file(&got);
    files_tool(&["get".as_ref(), disks[1].as_os_str(), "/page.bin".as_ref(), got.as_os_str()]);
    assert!(std::fs::read(got).unwrap() == page, "a wrong byte");
}
