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

    /// Runs os/virtualbox.py.
    fn setup(&self, image: &Path) -> Output {
        self.command("python3")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("os/virtualbox.py"))
            .arg(image)
            .arg("--serial")
            .arg(&self.serial)
            .output()
            .unwrap()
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

#[test]
fn starts_in_virtualbox() {
    let image = build("virtualbox", "os/pwnslopsy.pwny");
    let Some(here) = VirtualBox::start(&image) else { return };
    worked(here.setup(&image));
    // The second time, the same PC gets a new disk.
    worked(here.setup(&image));
    assert_eq!(here.manage(&["list", "vms"]).lines().count(), 1);

    here.manage(&["startvm", "PwnSlopSy", "--type", "headless"]);
    here.wait("pwny> ");
    let out = here.setup(&image);
    assert!(String::from_utf8_lossy(&out.stderr).contains("turn it off first"));
    here.type_line("ping 10.0.2.2");
    here.wait("10.0.2.2 answers after");
    // The desktop fills the screen that VirtualBox shows.
    here.type_line("desktop");
    let shot = here.home.join("screen.png");
    let start = Instant::now();
    loop {
        here.manage(&["controlvm", "PwnSlopSy", "screenshotpng", shot.to_str().unwrap()]);
        // A PNG has its width and height right after its first 16 bytes.
        let bytes = fs::read(&shot).unwrap();
        if bytes[16..24] == [0, 0, 4, 0, 0, 0, 3, 0] && bytes.len() > 7_000 {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "{} bytes", bytes.len());
        thread::sleep(Duration::from_millis(100));
    }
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
