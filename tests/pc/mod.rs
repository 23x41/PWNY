//! A virtual PC for tests: starts a disk image, types, and reads the screen and the serial port.
#![allow(dead_code)]

pub mod line;
pub mod net;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, thread};

pub const IMITATED: &[&str] = &["-cpu", "max"];
/// With a graphics card that PwnSlopSy doesn't know, so it stays with the text screen.
pub const TEXT_ONLY: &[&str] = &["-cpu", "max", "-vga", "cirrus"];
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
    compile(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file), &dir)
}

/// The same for any file. The image goes into `dir`.
pub fn compile(file: &Path, dir: &Path) -> PathBuf {
    let image = dir.join("disk.img");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc"))
        .arg("--bare")
        .arg(file)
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
    /// Where the pointer is, if we know.
    pointer: Option<(i32, i32)>,
}

impl Pc {
    /// `more` are further options for QEMU, such as `REAL` and disks.
    pub fn start(image: &Path, more: &[&str]) -> Pc {
        Pc::start_with(image, more, true)
    }

    /// Without a serial port, which many PCs don't have. Then only the screen says anything.
    pub fn start_without_serial(image: &Path, more: &[&str]) -> Pc {
        Pc::start_with(image, more, false)
    }

    fn start_with(image: &Path, more: &[&str], has_serial: bool) -> Pc {
        let dir = image.parent().unwrap();
        // The path of a socket has to be short, so name it from its own folder.
        for name in ["serial", "monitor"] {
            let _ = fs::remove_file(dir.join(name));
        }
        let child = Command::new("qemu-system-x86_64")
            .current_dir(dir)
            .args(["-display", "none", "-no-reboot", "-drive"])
            .arg(format!("format=raw,index=0,file={}", image.display()))
            .args(["-serial", if has_serial { "unix:serial,server,nowait" } else { "none" }])
            .args(["-monitor", "unix:monitor,server,nowait"])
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
        let serial = if has_serial { connect("serial") } else { UnixStream::pair().unwrap().0 };
        let monitor = connect("monitor");
        serial.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        monitor.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut pc = Pc { child, serial, monitor, pictures: dir.join("picture.ppm"), got: String::new(), seen: 0, pointer: None };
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
            let count = match self.monitor.read(&mut bytes) {
                Ok(count) if count > 0 => count,
                // It may have ended by itself: with 0 after the PC has restarted, and otherwise by a mistake.
                other => {
                    thread::sleep(Duration::from_millis(200));
                    panic!("QEMU's monitor doesn't answer: {other:?}, it has ended: {:?}, and the PC said: {}", self.child.try_wait(), self.got)
                }
            };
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

pub type Shot = (usize, usize, Vec<u8>);

/// What letters look like, to read them in a picture. Learned from the text screen.
pub struct Letters {
    /// 16 rows of 8 dots for each letter.
    shapes: HashMap<char, [u8; 16]>,
}

impl Letters {
    /// Where `text` is in the picture, in any two colors, with letters that are `step` dots apart.
    fn search(&self, picture: &Shot, text: &str, step: usize) -> Option<(usize, usize)> {
        let (width, height, pixels) = picture;
        let shapes: Vec<&[u8; 16]> = text.chars().map(|c| &self.shapes[&c]).collect();
        let color = |x: usize, y: usize| &pixels[(y * width + x) * 3..][..3];
        // The first dot that belongs to the text, seen from its corner.
        let (dx, dy) = (0..16 * step * shapes.len())
            .map(|i| (i % (step * shapes.len()), i / (step * shapes.len())))
            .find(|(x, y)| x % step < 8 && shapes[x / step][*y] >> (7 - x % step) & 1 == 1)?;
        let across = width.checked_sub(step * shapes.len())? + 1;
        (0..height - 15).flat_map(|y| (0..across).map(move |x| (x, y))).find(|(x, y)| {
            let ink = color(x + dx, y + dy);
            shapes.iter().enumerate().all(|(i, shape)| {
                shape.iter().enumerate().all(|(row, bits)| {
                    (0..8).all(|dot| {
                        (bits >> (7 - dot) & 1 == 1) == (color(x + i * step + dot, y + row) == ink)
                    })
                })
            })
        })
    }

    pub fn find(&self, picture: &Shot, text: &str) -> Option<(usize, usize)> {
        self.search(picture, text, 8)
    }

    /// On the text screen, where each letter has a ninth column.
    pub fn find_wide(&self, picture: &Shot, text: &str) -> Option<(usize, usize)> {
        self.search(picture, text, 9)
    }
}

impl Pc {
    /// Prints letters on PwnSlopSy's text screen, and looks at them.
    pub fn learn_letters(&mut self) -> Letters {
        self.send("clear\r");
        self.wait("pwny> ");
        self.send("!#%()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ\r");
        self.wait("pwny> ");
        self.send("[]_abcdefghijklmnopqrstuvwxyz|\r");
        self.wait("pwny> ");
        let text = self.screen();
        let (width, _, pixels) = self.picture();
        let mut shapes = HashMap::from([(' ', [0; 16])]);
        for (row, line) in text.lines().enumerate() {
            for (column, letter) in line.chars().enumerate() {
                let mut shape = [0; 16];
                for (y, bits) in shape.iter_mut().enumerate() {
                    for x in 0..8 {
                        let at = ((row * 16 + y) * width + column * 9 + x) * 3;
                        *bits = *bits << 1 | u8::from(pixels[at..at + 3] != [0, 0, 0]);
                    }
                }
                // Not where the cursor blinks.
                if letter != ' ' {
                    shapes.entry(letter).or_insert(shape);
                }
            }
        }
        Letters { shapes }
    }

    /// Waits until `text` can be read in the picture, and gives back where.
    pub fn wait_text(&mut self, letters: &Letters, text: &str) -> (usize, usize) {
        let start = Instant::now();
        loop {
            self.listen();
            let picture = self.picture();
            if let Some(place) = letters.find(&picture, text) {
                return place;
            }
            let shot = self.pictures.display();
            assert!(start.elapsed() < Duration::from_secs(20), "can't read {text:?} in {shot}\n{}", self.got);
            thread::sleep(Duration::from_millis(100));
        }
    }
}

/// The mouse on PwnSlopSy's desktop.
impl Pc {
    pub fn point(&mut self, x: usize, y: usize) {
        let (x, y) = (x as i32, y as i32);
        // First into the corner, if it isn't known where the pointer is.
        let (from_x, from_y) = self.pointer.unwrap_or_else(|| {
            self.slide(-1100, -800);
            (0, 0)
        });
        self.slide(x - from_x, y - from_y);
        self.pointer = Some((x, y));
    }

    /// In small steps, because QEMU keeps only a few moves for a PC that hasn't read them yet.
    pub fn slide(&mut self, right: i32, down: i32) {
        self.pointer = None;
        let steps = right.abs().max(down.abs()) / 100 + 1;
        for i in 0..steps {
            let part = |all: i32| all * (i + 1) / steps - all * i / steps;
            self.order(&format!("mouse_move {} {}", part(right), part(down)));
            thread::sleep(Duration::from_millis(10));
        }
        thread::sleep(Duration::from_millis(30));
    }

    pub fn button(&mut self, down: bool) {
        self.order(if down { "mouse_button 1" } else { "mouse_button 0" });
        thread::sleep(Duration::from_millis(40));
    }

    pub fn click(&mut self, x: usize, y: usize) {
        self.point(x, y);
        self.button(true);
        self.button(false);
    }

    pub fn click_text(&mut self, letters: &Letters, text: &str) {
        let (x, y) = self.wait_text(letters, text);
        self.click(x + 4, y + 8);
    }

    pub fn wait_no_text(&mut self, letters: &Letters, text: &str) {
        let start = Instant::now();
        while letters.find(&self.picture(), text).is_some() {
            assert!(start.elapsed() < Duration::from_secs(20), "{text:?} is still there");
            thread::sleep(Duration::from_millis(100));
        }
    }
}
