"""Compares JPEG pictures with libjpeg: jpegs.py PROGRAM SEED [FILE]. Needs Pillow and `cjpeg`.

With FILE, the pictures are also written there with the sums that should come out, for stored.py, which needs neither.
"""
import io
import random
import struct
import subprocess
import sys

from PIL import Image

from shared import ask, dot_sum

LUCK = random.Random(int(sys.argv[2]))


def scene(width, height, kind):
    picture = Image.new("RGB", (width, height))
    a, b, c = (LUCK.randint(1, 9) for _ in range(3))
    dots = []
    for y in range(height):
        for x in range(width):
            if kind == 0:
                dots.append(tuple(LUCK.randrange(256) for _ in range(3)))
            elif kind == 1:
                dots.append((x * a % 256, y * b % 256, (x + y) * c % 256))
            else:
                dots.append((250, 20 * a, 9) if (x // (a + 2) + y // (b + 2)) % 2 else (10 * b, 200, 25 * c))
    picture.putdata(dots)
    return picture


def made_by_pillow(picture):
    more = {"quality": LUCK.choice([1, 20, 50, 75, 90, 100]), "progressive": LUCK.random() < 0.5, "optimize": LUCK.random() < 0.5}
    mode = LUCK.choice(["RGB", "RGB", "RGB", "L", "CMYK"])
    if mode != "L":
        more["subsampling"] = LUCK.randrange(3)
    if LUCK.random() < 0.3:
        more["restart_marker_blocks"] = LUCK.randint(1, 5)
    out = io.BytesIO()
    picture.convert(mode).save(out, "JPEG", **more)
    return f"{mode} {more}", out.getvalue()


def made_by_cjpeg(picture):
    plain = io.BytesIO()
    picture.save(plain, "PPM")
    more = ["-quality", str(LUCK.choice([5, 30, 75, 95]))]
    more += LUCK.choice([[], ["-progressive"], ["-optimize"]])
    more += LUCK.choice([[], ["-rgb"], ["-grayscale"]])
    if "-grayscale" not in more:
        more += ["-sample", LUCK.choice(["1x1", "2x1", "1x2", "2x2", "4x1", "1x4", "4x2", "2x2,1x2,2x1", "2x2,2x1,1x1", "1x1,2x2,1x2", "4x1,2x1,1x1"])]
    if LUCK.random() < 0.3:
        more += ["-restart", LUCK.choice(["1", "3B"])]
    made = subprocess.run(["cjpeg", *more], input=plain.getvalue(), stdout=subprocess.PIPE, check=True)
    return "cjpeg " + " ".join(more), made.stdout


def dots_of(file):
    picture = Image.open(io.BytesIO(file))
    if picture.mode == "CMYK":
        out = bytearray()
        for cyan, magenta, yellow, key in picture.getdata():
            out += bytes([(255 - n) * (255 - key) // 255 for n in (yellow, magenta, cyan)]) + b"\xff"
        return picture.size, bytes(out)
    return picture.size, picture.convert("RGBA").tobytes("raw", "BGRA")


def main():
    cases = []
    for i in range(240):
        size = (LUCK.randint(1, 20), LUCK.randint(1, 20)) if i % 2 else (LUCK.randint(16, 90), LUCK.randint(16, 70))
        cases.append((size, *LUCK.choice([made_by_pillow, made_by_cjpeg])(scene(*size, LUCK.randrange(3)))))
    wrong, stored = 0, b""
    answers = ask(sys.argv[1], [file for _, _, file in cases], True)
    for (size, name, file), (width, height, broken, dots) in zip(cases, answers):
        size, want = dots_of(file)
        stored += struct.pack("<IHHQ", len(file), *size, dot_sum(want)) + file
        if (width, height) == size and not broken and dots == want:
            continue
        wrong += 1
        far = max((abs(a - b) for a, b in zip(dots, want)), default=0) if width else 0
        print(f"{name}, {size}: {width} by {height}, broken {broken}, up to {far} away")
    print(f"{len(cases)} pictures, {wrong} wrong")
    if len(sys.argv) > 3:
        open(sys.argv[3], "wb").write(stored)
    sys.exit(wrong > 0)


main()
