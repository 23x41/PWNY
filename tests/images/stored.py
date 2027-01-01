"""Reads the JPEG pictures in jpegs.dat, which jpegs.py has written, and damaged ones: stored.py PROGRAM FILE SEED"""
import random
import struct
import sys

from shared import ask

LUCK = random.Random(int(sys.argv[3]))


def damaged(file):
    file = bytearray(file)
    for _ in range(LUCK.choice([1, 1, 2, 10])):
        kind = LUCK.randrange(5)
        # Most of what can go wrong is in the parts in front.
        at = LUCK.randrange(len(file) if LUCK.random() < 0.5 else min(len(file), 700))
        if kind == 0:
            del file[at:]
        elif kind == 1:
            file[at] = LUCK.choice([0, 1, 255, LUCK.randrange(256)])
        elif kind == 2:
            file[at] ^= 1 << LUCK.randrange(8)
        elif kind == 3:
            del file[at : at + LUCK.randint(1, 30)]
        else:
            file[at:at] = file[LUCK.randrange(len(file)) :][: LUCK.randint(1, 300)]
        if not file:
            return b"\xff\xd8\xff"
    return bytes(file)


def main():
    data, files, wants, at = open(sys.argv[2], "rb").read(), [], [], 0
    while at < len(data):
        size, width, height, total = struct.unpack_from("<IHHQ", data, at)
        files.append(data[at + 16 : at + 16 + size])
        wants.append((width, height, 0, total))
        at += 16 + size
    wrong = sum(got != want for got, want in zip(ask(sys.argv[1], files), wants))
    bad = []
    while len(bad) < 3000:
        file = damaged(LUCK.choice(files))
        # A size of some thousand dots is no damage, and only takes long.
        at = next((file.find(mark) for mark in (b"\xff\xc0", b"\xff\xc1", b"\xff\xc2") if mark in file), -1)
        if at < 0 or len(file) < at + 9 or struct.unpack_from(">H", file, at + 5)[0] * struct.unpack_from(">H", file, at + 7)[0] < 1 << 18 or LUCK.random() < 0.02:
            bad.append(file)
    answers = ask(sys.argv[1], bad)
    print(f"{len(files)} pictures, {wrong} wrong, {len(bad)} damaged, {sum(a[0] == 0 for a in answers)} of them refused, {sum(a[2] for a in answers)} incomplete")
    sys.exit(wrong > 0)


main()
