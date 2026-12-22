#!/usr/bin/env python3
"""Makes a PC for PwnSlopSy in VirtualBox, or gives the one that it made before a new disk.

    python3 os/virtualbox.py pwnslopsy.img
    python3 os/virtualbox.py pwnslopsy.img --name Other --serial output.txt

`--name` is the PC's name in VirtualBox, PwnSlopSy by default. `--serial` names a file that gets everything
PwnSlopSy prints. PCs that this program didn't make are never changed.

The PC also gets a disk of 64 MiB for files. That one stays the same when there is a new image.
"""
import argparse
import os
import shutil
import subprocess
import sys
import tempfile

import files

# Marks the PCs that are ours to change.
MARK = "PwnSlopSy/made-by"
MEMORY = 256
FILES = 64
MIB = 1 << 20


def box(*arguments, may_fail=False):
    done = subprocess.run(["VBoxManage", *map(str, arguments)], capture_output=True, text=True)
    if done.returncode and not may_fail:
        sys.exit(f"VBoxManage {arguments[0]} failed:\n{done.stderr.strip()}")
    return done.stdout if done.returncode == 0 else None


def facts(name):
    """What VirtualBox knows about a PC, or None if there is none with this name."""
    text = box("showvminfo", name, "--machinereadable", may_fail=True)
    if text is None:
        return None
    lines = (line.split("=", 1) for line in text.splitlines() if "=" in line)
    return {key.strip('"'): value.strip('"') for key, value in lines}


def make(name):
    box("createvm", "--name", name, "--ostype", "Other_64", "--register")
    box("setextradata", name, MARK, "os/virtualbox.py")
    # The graphics card has to be VBoxVGA: PwnSlopSy doesn't know the pixels of the others.
    box("modifyvm", name, "--memory", MEMORY, "--vram", 32, "--graphicscontroller", "vboxvga",
        "--firmware", "bios", "--ioapic", "on", "--rtc-use-utc", "on",
        "--mouse", "ps2", "--keyboard", "ps2", "--audio-enabled", "off",
        "--nic1", "nat", "--nictype1", "82540EM")
    box("storagectl", name, "--name", "IDE", "--add", "ide", "--controller", "PIIX4")


def put_disk(name, image, folder):
    disk = os.path.join(folder, "pwnslopsy.vdi")
    place = ("storageattach", name, "--storagectl", "IDE", "--port", 0, "--device", 0)
    if os.path.exists(disk):
        box(*place, "--medium", "none")
        box("closemedium", "disk", disk, "--delete")
    with tempfile.TemporaryDirectory() as temporary:
        # VirtualBox wants whole MiB, and the image is smaller than one.
        whole = os.path.join(temporary, "whole.img")
        shutil.copyfile(image, whole)
        os.truncate(whole, (os.path.getsize(image) // MIB + 1) * MIB)
        box("convertfromraw", whole, disk, "--format", "VDI")
    box(*place, "--type", "hdd", "--medium", disk)


def put_files(name, folder):
    """A disk for files, unless the PC has one: whatever is on it belongs to the user."""
    disk = os.path.join(folder, "files.vdi")
    if os.path.exists(disk):
        return
    with tempfile.TemporaryDirectory() as temporary:
        empty = os.path.join(temporary, "files.img")
        files.make(empty, FILES, None)
        box("convertfromraw", empty, disk, "--format", "VDI")
    box("storageattach", name, "--storagectl", "IDE", "--port", 1, "--device", 0, "--type", "hdd", "--medium", disk)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("image")
    parser.add_argument("--name", default="PwnSlopSy")
    parser.add_argument("--serial")
    options = parser.parse_args()
    if not shutil.which("VBoxManage"):
        sys.exit("VirtualBox isn't installed: there is no VBoxManage")
    with open(options.image, "rb") as image:
        if image.read(512)[510:] != b"\x55\xaa":
            sys.exit(f"{options.image} can't start a PC. Build it with pwnyc --bare")

    known = facts(options.name)
    if known is None:
        make(options.name)
        known = facts(options.name)
        print(f"made the PC {options.name}")
    elif "os/virtualbox.py" not in (box("getextradata", options.name, MARK) or ""):
        sys.exit(f"there is a PC named {options.name} already, and it isn't from here. Try --name")
    if known["VMState"] not in ("poweroff", "aborted"):
        sys.exit(f"{options.name} is {known['VMState']}, turn it off first")
    folder = os.path.dirname(known["CfgFile"])
    put_disk(options.name, options.image, folder)
    put_files(options.name, folder)
    if options.serial:
        serial = os.path.abspath(options.serial)
        box("modifyvm", options.name, "--uart1", "0x3f8", 4, "--uartmode1", "file", serial)
    print(f"{options.name} has the disk {options.image}. Start it with:")
    print(f"  VBoxManage startvm {options.name}")


if __name__ == "__main__":
    main()
