//! A virtual PC for tests: starts a disk image, types, and reads the screen and the serial port.
#![allow(dead_code)]

pub mod net;

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, thread};

pub const IMITATED: &[&str] = &["-cpu", "max"];
pub const REAL: &[&str] = &["-enable-kvm", "-cpu", "host"];

/// True if this PC can run virtual PCs inside virtual PCs with its own processor.
pub fn real_amd_v() -> bool {
    let nested = fs::read_to_string("/sys/module/kvm_amd/parameters/nested").unwrap_or_default();
    let kvm = fs::OpenOptions::new().read(true).write(true).open("/dev/kvm");
    let can = matches!(nested.trim(), "1" | "Y") && kvm.is_ok();
    if !can {
        eprintln!("skipped: needs an AMD processor, nested virtualization and access to /dev/kvm");
    }
    can
}

/// Compiles a file of this project for bare metal, into a folder for this test.
pub fn build(test: &str, file: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let image = dir.join("disk.img");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc"))
        .arg("--bare")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .arg("-o")
        .arg(&image)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    image
}

pub struct Pc {
    child: Child,
    serial: UnixStream,
    monitor: UnixStream,
    pictures: PathBuf,
    /// Everything that came from the serial port.
    pub got: String,
    /// Where `wait` goes on looking.
    seen: usize,
}

impl Pc {
    /// `more` are further options for QEMU, such as `REAL` and disks.
    pub fn start(image: &Path, more: &[&str]) -> Pc {
        let dir = image.parent().unwrap();
        // The path of a socket has to be short, so name it from its own folder.
        for name in ["serial", "monitor"] {
            let _ = fs::remove_file(dir.join(name));
        }
        let child = Command::new("qemu-system-x86_64")
            .current_dir(dir)
            .args(["-display", "none", "-no-reboot", "-drive"])
            .arg(format!("format=raw,index=0,file={}", image.display()))
            .args(["-serial", "unix:serial,server,nowait", "-monitor", "unix:monitor,server,nowait"])
            .args(more)
            .stdin(Stdio::null())
            .spawn()
            .expect("these tests need qemu-system-x86_64");
        let connect = |name: &str| {
            let start = Instant::now();
            loop {
                let path = dir.join(name);
                let short = path.strip_prefix(std::env::current_dir().unwrap()).unwrap_or(&path);
                match UnixStream::connect(short) {
                    Ok(stream) => return stream,
                    Err(e) if start.elapsed() > Duration::from_secs(10) => panic!("{name}: {e}"),
                    Err(_) => thread::sleep(Duration::from_millis(10)),
                }
            }
        };
        let (serial, monitor) = (connect("serial"), connect("monitor"));
        serial.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        monitor.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut pc = Pc { child, serial, monitor, pictures: dir.join("picture.ppm"), got: String::new(), seen: 0 };
        pc.answer();
        pc
    }

    fn listen(&mut self) {
        let mut bytes = [0; 4096];
        if let Ok(count) = self.serial.read(&mut bytes) {
            self.got += &bytes[..count].iter().map(|b| char::from(*b)).collect::<String>();
        }
    }

    /// Waits until the serial port sends `text`, after what the last call found.
    pub fn wait(&mut self, text: &str) {
        self.wait_up_to(text, 30);
    }

    /// Waits until `text` is somewhere in everything that was ever sent.
    pub fn wait_all(&mut self, text: &str) {
        let start = Instant::now();
        while !self.got.contains(text) {
            self.listen();
            assert!(start.elapsed() < Duration::from_secs(30), "waited for {text:?}\n{}", self.got);
        }
        self.seen = self.got.len();
    }

    pub fn wait_up_to(&mut self, text: &str, seconds: u64) {
        let start = Instant::now();
        loop {
            self.listen();
            if let Some(at) = self.got[self.seen..].find(text) {
                self.seen += at + text.len();
                return;
            }
            let ended = self.child.try_wait().unwrap();
            if ended.is_some() || start.elapsed() > Duration::from_secs(seconds) {
                let screen = if ended.is_none() { self.screen() } else { "the PC stopped".into() };
                panic!("waited for {text:?}\n--- serial\n{}\n--- screen\n{screen}", self.got);
            }
        }
    }

    /// Sends text to the serial port.
    pub fn send(&mut self, text: &str) {
        self.serial.write_all(text.as_bytes()).unwrap();
    }

    /// Reads what the monitor says, up to its next prompt.
    fn answer(&mut self) -> String {
        let mut got = String::new();
        let mut bytes = [0; 4096];
        while !got.ends_with("(qemu) ") {
            let count = self.monitor.read(&mut bytes).expect("QEMU's monitor doesn't answer");
            assert!(count > 0, "QEMU stopped");
            got += &String::from_utf8_lossy(&bytes[..count]);
        }
        got
    }

    pub fn order(&mut self, command: &str) -> String {
        self.monitor.write_all(format!("{command}\n").as_bytes()).unwrap();
        self.answer()
    }

    /// Presses keys by QEMU's names for them, such as `a`, `ret` or `alt-f1`.
    pub fn press(&mut self, keys: &str) {
        for key in keys.split_whitespace() {
            self.order(&format!("sendkey {key} 30"));
            thread::sleep(Duration::from_millis(60));
        }
    }

    /// Types a line on the keyboard, with Enter at the end.
    pub fn type_line(&mut self, text: &str) {
        let keys: Vec<String> = text
            .chars()
            .map(|c| match c {
                ' ' => "spc".into(),
                '.' => "dot".into(),
                '/' => "slash".into(),
                '-' => "minus".into(),
                c if c.is_ascii_uppercase() => format!("shift-{}", c.to_ascii_lowercase()),
                c => c.to_string(),
            })
            .collect();
        self.press(&format!("{} ret", keys.join(" ")));
    }

    /// The text screen, without empty space at the ends of lines.
    pub fn screen(&mut self) -> String {
        let dump = self.order("xp /4000xb 0xb8000");
        let bytes: Vec<u8> = dump
            .lines()
            .filter_map(|line| line.split_once(": "))
            .flat_map(|(_, row)| row.split_whitespace())
            .filter_map(|b| u8::from_str_radix(b.trim_start_matches("0x"), 16).ok())
            .collect();
        let letters: Vec<char> = bytes.iter().step_by(2).map(|b| char::from(*b)).collect();
        let rows = letters.chunks(80).map(|r| r.iter().collect::<String>().trim_end().to_string());
        rows.collect::<Vec<_>>().join("\n")
    }

    /// What a monitor would show: width, height, and three bytes for each pixel.
    pub fn picture(&mut self) -> (usize, usize, Vec<u8>) {
        self.order("screendump picture.ppm");
        let bytes = fs::read(&self.pictures).unwrap();
        let mut parts = bytes.splitn(4, |b| b.is_ascii_whitespace());
        let mut number = || String::from_utf8_lossy(parts.next().unwrap()).parse().ok();
        let (_, width, height): (Option<usize>, _, _) = (number(), number(), number());
        let (width, height): (usize, usize) = (width.unwrap(), height.unwrap());
        let start = bytes.len() - width * height * 3;
        (width, height, bytes[start..].to_vec())
    }

    /// Waits for a picture that is right.
    pub fn wait_picture(&mut self, right: impl Fn(&(usize, usize, Vec<u8>)) -> bool) {
        let start = Instant::now();
        loop {
            self.listen();
            let picture = self.picture();
            if right(&picture) {
                return;
            }
            let size = (picture.0, picture.1);
            assert!(start.elapsed() < Duration::from_secs(20), "{size:?}\n{}", self.got);
            thread::sleep(Duration::from_millis(100));
        }
    }

    pub fn wait_screen(&mut self, text: &str, seconds: u64) {
        let start = Instant::now();
        loop {
            self.listen();
            let screen = self.screen();
            if screen.contains(text) {
                return;
            }
            if start.elapsed() > Duration::from_secs(seconds) {
                panic!("waited for {text:?}\n--- screen\n{screen}\n--- serial\n{}", self.got);
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Pc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
