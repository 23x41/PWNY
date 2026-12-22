//! Starts PwnSlopSy in VirtualBox, with os/virtualbox.py. Skipped if VirtualBox isn't there.
//!
//! VirtualBox gets a folder of its own for its settings, so the user's PCs are never touched.

mod pc;

use pc::build;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};
use std::{fs, thread};

struct VirtualBox {
    home: PathBuf,
    serial: PathBuf,
    /// Each test talks to a VirtualBox of its own.
    socket: String,
}

impl VirtualBox {
    /// VirtualBox with an empty list of PCs, or `None` if it can't be used here.
    fn start(image: &Path) -> Option<VirtualBox> {
        let found = Command::new("VBoxManage").arg("--version").output();
        if !found.is_ok_and(|out| out.status.success()) || !Path::new("/dev/vboxdrv").exists() {
            eprintln!("skipped: needs VirtualBox");
            return None;
        }
        let dir = image.parent().unwrap();
        let test = dir.file_name().unwrap().to_str().unwrap();
        let socket = format!("pwny-{test}-{}", std::process::id());
        let here = VirtualBox { home: dir.join("home"), serial: dir.join("serial.txt"), socket };
        let machines = dir.join("machines");
        fs::create_dir_all(&machines).unwrap();
        here.manage(&["setproperty", "machinefolder", machines.to_str().unwrap()]);
        assert_eq!(here.manage(&["list", "vms"]).trim(), "");
        Some(here)
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command.env("VBOX_USER_HOME", &self.home).env("VBOX_IPC_SOCKETID", &self.socket);
        command
    }

    fn manage(&self, arguments: &[&str]) -> String {
        let out = self.command("VBoxManage").args(arguments).output().unwrap();
        assert!(out.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Runs os/virtualbox.py, with a serial port for `wait`.
    fn setup(&self, image: &Path) -> Output {
        self.setup_as_users_do(image).arg("--serial").arg(&self.serial).output().unwrap()
    }

    fn setup_as_users_do(&self, image: &Path) -> Command {
        let mut command = self.command("python3");
        command.arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("os/virtualbox.py")).arg(image);
        command
    }

    /// What the PC shows, as a PNG.
    fn picture(&self) -> Vec<u8> {
        let shot = self.home.join("screen.png");
        self.manage(&["controlvm", "PwnSlopSy", "screenshotpng", shot.to_str().unwrap()]);
        fs::read(&shot).unwrap()
    }

    fn wait_picture(&self, right: impl Fn(&[u8]) -> bool) -> Vec<u8> {
        let start = Instant::now();
        loop {
            let bytes = self.picture();
            if right(&bytes) {
                return bytes;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "{} bytes", bytes.len());
            thread::sleep(Duration::from_millis(200));
        }
    }

    fn wait(&self, text: &str) {
        let start = Instant::now();
        loop {
            let got = fs::read(&self.serial).unwrap_or_default();
            let got = String::from_utf8_lossy(&got);
            if got.contains(text) {
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "waited for {text:?}\n{got}");
            thread::sleep(Duration::from_millis(100));
        }
    }

    fn type_line(&self, text: &str) {
        self.manage(&["controlvm", "PwnSlopSy", "keyboardputstring", text]);
        self.manage(&["controlvm", "PwnSlopSy", "keyboardputscancode", "1c", "9c"]);
    }
}

impl Drop for VirtualBox {
    fn drop(&mut self) {
        let _ = self.command("VBoxManage").args(["controlvm", "PwnSlopSy", "poweroff"]).output();
        // Turning it off takes a moment.
        for _ in 0..50 {
            let gone = self.command("VBoxManage").args(["unregistervm", "PwnSlopSy", "--delete"]).output();
            if gone.is_ok_and(|out| out.status.success()) {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

fn worked(out: Output) {
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// A PNG has its width and height right after its first 16 bytes.
fn is_desktop(png: &[u8]) -> bool {
    png[16..24] == [0, 0, 4, 0, 0, 0, 3, 0] && png.len() > 7_000
}

/// With exactly the settings of the README, so without a serial port.
#[test]
fn takes_keys_without_a_serial_port() {
    let image = build("virtualbox_plain", "os/pwnslopsy.pwny");
    let Some(here) = VirtualBox::start(&image) else { return };
    worked(here.setup_as_users_do(&image).output().unwrap());
    here.manage(&["startvm", "PwnSlopSy", "--type", "headless"]);
    let before = here.wait_picture(is_desktop);
    thread::sleep(Duration::from_secs(1));
    // The list of commands fills the terminal, which makes the file much larger.
    here.type_line("help");
    here.wait_picture(|png| is_desktop(png) && png.len() > before.len() + 2_000);
}

#[test]
fn starts_in_virtualbox() {
    let image = build("virtualbox", "os/pwnslopsy.pwny");
    let Some(here) = VirtualBox::start(&image) else { return };
    worked(here.setup(&image));
    let files = image.parent().unwrap().join("machines/PwnSlopSy/files.vdi");
    let before = fs::read(&files).unwrap();
    // The second time, the same PC gets a new disk. The one with the files stays.
    worked(here.setup(&image));
    assert!(fs::read(&files).unwrap() == before);
    assert_eq!(here.manage(&["list", "vms"]).lines().count(), 1);

    here.manage(&["startvm", "PwnSlopSy", "--type", "headless"]);
    here.wait("Files: 63 of 64 MiB free");
    here.wait("pwny> ");
    let out = here.setup(&image);
    assert!(String::from_utf8_lossy(&out.stderr).contains("turn it off first"));
    here.type_line("ping 10.0.2.2");
    here.wait("10.0.2.2 answers after");
    // The desktop fills the screen that VirtualBox shows.
    here.wait_picture(is_desktop);
}

/// More than the BIOS can reach at once.
#[test]
fn starts_a_large_program() {
    let image = build("virtualbox_large", "tests/large.pwny");
    assert!(fs::metadata(&image).unwrap().len() > 2 << 20);
    let Some(here) = VirtualBox::start(&image) else { return };
    worked(here.setup(&image));
    here.manage(&["startvm", "PwnSlopSy", "--type", "headless"]);
    here.wait("first last zeros\n");
}

#[test]
fn leaves_other_pcs_alone() {
    let image = build("virtualbox_other", "os/pwnslopsy.pwny");
    let Some(here) = VirtualBox::start(&image) else { return };
    here.manage(&["createvm", "--name", "PwnSlopSy", "--register"]);
    let before = here.manage(&["showvminfo", "PwnSlopSy", "--machinereadable"]);
    let out = here.setup(&image);
    assert!(String::from_utf8_lossy(&out.stderr).contains("it isn't from here"));
    assert_eq!(before, here.manage(&["showvminfo", "PwnSlopSy", "--machinereadable"]));
}
