#!/usr/bin/env python3
"""Packs the disks of the virtual PCs into one image for PwnSlopSy.

    python3 os/pack.py guests.img catg64:512=os.img,apps.img invisos:128=boot.img,root.img

Each argument is a virtual PC: its name, its memory in MiB, and its disks, the one to start from first.
The images are copied, so nothing a guest writes changes the originals.
"""
import os
import struct
import sys

SECTOR = 512


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    entries, files, at = [], [], 2048
    for argument in sys.argv[2:]:
        try:
            vm, disks = argument.split("=")
            name, memory = vm.split(":")
        except ValueError:
            sys.exit(f"{argument} should look like name:memory=disk,disk")
        if not 0 < len(name) < 16:
            sys.exit(f"the name {name!r} should have 1 to 15 letters")
        for unit, path in enumerate(disks.split(",")):
            sectors = -(-os.path.getsize(path) // SECTOR)
            entries.append(struct.pack("<16sIIII", name.encode(), unit, int(memory), at, sectors))
            files.append((path, at))
            at += -(-sectors // 2048) * 2048
    if len(entries) > 15:
        sys.exit("there is only room for 15 disks")
    with open(sys.argv[1], "wb") as out:
        out.write(b"PWNYDISK" + struct.pack("<Q", len(entries)) + b"".join(entries))
        for path, start in files:
            out.seek(start * SECTOR)
            with open(path, "rb") as disk:
                # Leave empty parts empty, so that the image stays small on this disk.
                while block := disk.read(1 << 20):
                    if block.count(0) == len(block):
                        out.seek(len(block), os.SEEK_CUR)
                    else:
                        out.write(block)
        out.truncate(at * SECTOR)


if __name__ == "__main__":
    main()
