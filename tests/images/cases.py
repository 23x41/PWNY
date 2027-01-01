"""Makes PNG and GIF pictures of every kind, and damaged ones, for image.pwny: cases.py PROGRAM SEED

Nobody else has to read them, since their dots are known before they are written.
"""
import random
import struct
import sys
import zlib

from shared import ask, dot_sum

LUCK = random.Random(int(sys.argv[2]))
PASSES = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)]


def part(name, data):
    return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))


def guess(left, above, corner):
    far = [abs(above - corner), abs(left - corner), abs(left + above - 2 * corner)]
    return [left, above, corner][far.index(min(far))]


def filtered(rows, step):
    """The bytes of the rows, each with a filter in front."""
    out, before = b"", None
    for row in rows:
        before = before or bytes(len(row))
        kind = LUCK.randrange(5)
        line = bytearray([kind])
        for i, byte in enumerate(row):
            left = row[i - step] if i >= step else 0
            corner = before[i - step] if i >= step else 0
            take = [0, left, before[i], (left + before[i]) // 2, guess(left, before[i], corner)][kind]
            line.append(byte - take & 255)
        out += line
        before = row
    return out


def numbers_of(kind, most, width, height):
    """Random dots, or some that are easy to pack."""
    amount = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[kind]
    plain = LUCK.random() < 0.5
    dots = []
    for y in range(height):
        for x in range(width):
            dots.append(tuple((x * (n + 1) + y * 3) * 7 % (most + 1) if plain else LUCK.randint(0, most) for n in range(amount)))
    return dots


def as_byte(number, depth):
    return round(number * 255 / ((1 << depth) - 1))


def png(kind, depth, width, height, woven, parts=True):
    """A file and the dots that should come out of it."""
    most = (1 << depth) - 1
    colors = [bytes(LUCK.randrange(256) for _ in range(3)) for _ in range(LUCK.randint(1, 1 << min(depth, 8)))]
    dots = numbers_of(kind, min(most, len(colors) - 1) if kind == 3 else most, width, height)
    step = max(1, len(dots[0]) * depth // 8)
    packed = b""
    for left, top, right, down in PASSES if woven else [(0, 0, 1, 1)]:
        rows = []
        for y in range(top, height, down):
            row = [n for x in range(left, width, right) for n in dots[y * width + x]]
            if depth == 16:
                row = struct.pack(f">{len(row)}H", *row)
            elif depth < 8:
                bits = "".join(f"{n:0{depth}b}" for n in row)
                bits += "0" * (-len(bits) % 8)
                row = bytes(int(bits[i : i + 8], 2) for i in range(0, len(bits), 8))
            if row:
                rows.append(bytes(row))
        packed += filtered(rows, step)
    packed = zlib.compress(packed, LUCK.choice([0, 1, 6, 9]))
    file = b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", width, height, depth, kind, 0, 0, woven))
    if LUCK.random() < 0.3:
        file += part(b"tEXt", b"Title\0A picture")
    hidden, seen = None, []
    if kind == 3:
        file += part(b"PLTE", b"".join(colors))
        if LUCK.random() < 0.5:
            seen = [LUCK.randrange(256) for _ in range(LUCK.randint(1, len(colors)))]
            file += part(b"tRNS", bytes(seen))
    elif kind in (0, 2) and LUCK.random() < 0.5:
        hidden = LUCK.choice(dots)
        file += part(b"tRNS", struct.pack(f">{len(hidden)}H", *hidden))
    at = 0
    while at < len(packed):
        size = LUCK.choice([1, 7, 100, len(packed)]) if len(packed) < 2000 else LUCK.choice([0, 500, len(packed)])
        file += part(b"IDAT", packed[at : at + size])
        at += size
    file += part(b"IEND", b"")
    out = bytearray()
    for dot in dots:
        cover = 255
        if kind == 3:
            red, green, blue = colors[dot[0]]
            cover = seen[dot[0]] if dot[0] < len(seen) else 255
        else:
            light = [as_byte(n, depth) for n in dot]
            if kind & 4:
                cover = light.pop()
            red, green, blue = light * (3 if len(light) == 1 else 1)
            if dot == hidden:
                cover = 0
        # A gray dot with few bits comes from a list of colors, and there it is empty.
        out += bytes(4) if cover == 0 and kind == 0 and depth <= 8 else bytes([blue, green, red, cover])
    return file, (width, height, 0, dot_sum(out))


def lzw(dots, size, late):
    """Packs them. `late` goes on with a full list of codes, which is allowed, and not every program thinks of it."""
    clear = 1 << size
    bits, held, out = 0, 0, bytearray()

    def put(code, width):
        nonlocal bits, held
        bits |= code << held
        held += width
        while held >= 8:
            out.append(bits & 255)
            bits >>= 8
            held -= 8

    width = size + 1
    put(clear, width)
    codes, free, row = {(i,): i for i in range(clear)}, clear + 2, ()
    for dot in dots:
        if row + (dot,) in codes:
            row += (dot,)
            continue
        put(codes[row], width)
        if free < 4096:
            codes[row + (dot,)] = free
            if free == 1 << width:
                width += 1
            free += 1
        elif not late or LUCK.random() < 0.001:
            put(clear, width)
            codes, free, width = {(i,): i for i in range(clear)}, clear + 2, size + 1
        row = (dot,)
    put(codes[row], width)
    # The reader knows one code more by now.
    if free == 1 << width and width < 12:
        width += 1
    put(clear + 1, width)
    put(0, 7)
    return bytes(out)


def gif(width, height, woven, late):
    size = LUCK.choice([2, 3, 4, 7, 8])
    amount = 1 << size
    colors = [bytes(LUCK.randrange(256) for _ in range(3)) for _ in range(amount)]
    plain = LUCK.random() < 0.5
    dots = [(x // 3 + y) % amount if plain else LUCK.randrange(amount) for y in range(height) for x in range(width)]
    left, top = LUCK.choice([(0, 0), (LUCK.randrange(5), LUCK.randrange(5))])
    whole, high = width + left + LUCK.randrange(3), height + top + LUCK.randrange(3)
    file = b"GIF89a" + struct.pack("<HHBBB", whole, high, 0x80 | size - 1, 0, 0) + b"".join(colors)
    if LUCK.random() < 0.3:
        file += b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00"
    hidden = LUCK.choice([None, LUCK.randrange(amount)])
    if hidden is not None:
        file += bytes([0x21, 0xF9, 4, 1, 0, 0, hidden, 0])
    own = LUCK.random() < 0.3
    file += b"," + struct.pack("<HHHHB", left, top, width, height, woven << 6 | (0x80 | size - 1 if own else 0))
    if own:
        colors.reverse()
        file += b"".join(colors)
    order = [y for first, step in [(0, 8), (4, 8), (2, 4), (1, 2)] for y in range(first, height, step)] if woven else range(height)
    packed = lzw([d for y in order for d in dots[y * width : y * width + width]], size, late)
    file += bytes([size])
    while packed:
        size = LUCK.randint(1, 255)
        file += bytes([len(packed[:size])]) + packed[:size]
        packed = packed[size:]
    file += b"\0;"
    out = bytearray(whole * high * 4)
    for i, dot in enumerate(dots):
        red, green, blue = colors[dot]
        at = ((i // width + top) * whole + i % width + left) * 4
        out[at : at + 4] = bytes(4) if dot == hidden else bytes([blue, green, red, 255])
    return file, (whole, high, 0, dot_sum(out))


def damaged(file):
    """A file with something wrong in it. Often its sums are made right again, so that the damage gets further."""
    file = bytearray(file)
    for _ in range(LUCK.choice([1, 1, 1, 3, 20])):
        kind = LUCK.randrange(6)
        at = LUCK.randrange(len(file))
        if LUCK.random() < 0.4:
            at = LUCK.randrange(min(60, len(file)))
        if kind == 0:
            del file[at:]
        elif kind == 1:
            file[at] = LUCK.randrange(256)
        elif kind == 2:
            file[at] ^= 1 << LUCK.randrange(8)
        elif kind == 3:
            file[at : at + LUCK.choice([1, 2, 4])] = LUCK.choice([b"\xff" * 4, bytes(4), b"\x7f\xff", b"\x80"])
        elif kind == 4:
            del file[at : at + LUCK.randint(1, 30)]
        else:
            file[at:at] = file[LUCK.randrange(len(file)) :][: LUCK.randint(1, 30)]
        if not file:
            return b"\x89PNG"
    if file[:8] == b"\x89PNG\r\n\x1a\n" and LUCK.random() < 0.7:
        at = 8
        while at + 12 <= len(file):
            size = int.from_bytes(file[at : at + 4], "big")
            if at + 12 + size > len(file):
                break
            file[at + 8 + size : at + 12 + size] = struct.pack(">I", zlib.crc32(file[at + 4 : at + 8 + size]))
            at += 12 + size
    return bytes(file)


def main():
    cases = []
    for kind, depths in [(0, [1, 2, 4, 8, 16]), (2, [8, 16]), (3, [1, 2, 4, 8]), (4, [8, 16]), (6, [8, 16])]:
        for depth in depths:
            for woven in (0, 1):
                for _ in range(8):
                    size = (LUCK.randint(1, 9), LUCK.randint(1, 9)) if LUCK.random() < 0.5 else (LUCK.randint(1, 50), LUCK.randint(1, 40))
                    cases.append((f"PNG of kind {kind} with {depth} bits, woven {woven}, {size}", *png(kind, depth, *size, woven)))
    for i in range(60):
        size = (LUCK.randint(1, 9), LUCK.randint(1, 9)) if i % 3 == 0 else (LUCK.randint(20, 120), LUCK.randint(20, 90))
        cases.append((f"GIF {i}, {size}", *gif(*size, i % 2, i % 4 > 1)))
    wrong = 0
    for (name, file, want), got in zip(cases, ask(sys.argv[1], [c[1] for c in cases])):
        if got != want:
            wrong += 1
            print(f"{name}: {got} instead of {want}")
    files = [damaged(LUCK.choice(cases)[1]) for _ in range(3000)]
    answers = ask(sys.argv[1], files)
    # Cut anywhere before its end, a picture is known to be incomplete, and what came is there.
    cuts = []
    for name, file, want in LUCK.sample(cases, 60):
        end = file.rindex(b"IEND") - 8 if file[1:4] == b"PNG" else len(file) - 3
        cuts.append((name, file[: LUCK.randrange(end)], want))
    for (name, file, want), got in zip(cuts, ask(sys.argv[1], [c[1] for c in cuts])):
        # The last bytes of the packed data are only its sum, so without them all dots can be there.
        if got[0] and not got[2] and got != want:
            wrong += 1
            print(f"{name}, cut to {len(file)} bytes: nobody noticed")
    print(f"{len(cases)} pictures, {wrong} wrong, {len(files)} damaged, {sum(a[0] == 0 for a in answers)} of them refused, {sum(a[2] for a in answers)} incomplete")
    sys.exit(wrong > 0)


main()
