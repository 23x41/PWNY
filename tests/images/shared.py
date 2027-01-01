"""For tests of pictures: talks with image.pwny, and adds up dots like it."""
import struct
import subprocess


def dot_sum(dots):
    total = 0
    for (dot,) in struct.iter_unpack("<I", dots):
        total = (total ^ dot) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return total


def ask(program, files, shows=False, limit=170):
    """For each file its width, its height, whether it is broken, and the sum over its dots or the dots themselves."""
    asked = b"".join(struct.pack("<Q", len(f) | shows << 63) + f for f in files) + bytes(8)
    out = subprocess.run([program], input=asked, stdout=subprocess.PIPE, timeout=limit)
    answers, at = [], 0
    for number in range(len(files)):
        if at + 32 > len(out.stdout):
            open("broken_picture", "wb").write(files[number])
            raise SystemExit(f"it ended with {out.returncode} at file {number}, which is in `broken_picture` now")
        width, height, broken, total = struct.unpack_from("<4Q", out.stdout, at)
        at += 32
        if shows and width:
            total = out.stdout[at : at + width * height * 4]
            at += width * height * 4
        answers.append((width, height, broken, total))
    return answers
