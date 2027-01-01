"""Lets tests/layout/paint.pwny draw pages. Usage: paint.py PROGRAM FILE   compares some of their dots with those of Chromium (painted.txt, made by paint_chromium.py)."""
import itertools, json, os, struct, subprocess, sys, threading, zlib

MEMORY = 1 << 26


def paint(program, cases):
    """Draws cases of (page, width, height, scrolled across, scrolled down, what). `what` is 1 to scroll around first. For each, gives back 0, or 1 if the memory was too small and 2 if
    there was too much to draw, the size of the whole page, and the picture with 4 bytes for each dot: blue, green, red and nothing. A seventh number is the memory."""
    child = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    def send():
        try:
            for page, width, height, across, down, what, *memory in cases: child.stdin.write(struct.pack('<8Q', 1, *(memory or [MEMORY]), width, height, across, down, what, len(page)) + page)
            child.stdin.write(bytes(64))
            child.stdin.close()
        except BrokenPipeError: pass
    threading.Thread(target=send, daemon=True).start()
    for page, width, height, *_ in cases:
        head = child.stdout.read(24)
        dots = child.stdout.read(width * height * 4)
        if len(head) < 24 or len(dots) < width * height * 4:
            print(f'the program ended at {page[:3000]!r}', file=sys.stderr, flush=True)
            os._exit(1)
        yield (*struct.unpack('<3Q', head), dots)
    child.wait()


def save(path, width, height, dots):
    """Writes a picture in a format that `convert` reads."""
    with open(path, 'wb') as out: out.write(b'P6 %d %d 255\n' % (width, height) + bytes(b for i in range(0, len(dots), 4) for b in (dots[i + 2], dots[i + 1], dots[i])))


STEP = 7
NEAR = 24                                        # so much may a color differ


def same(a, b): return all(abs(x - y) <= NEAR for x, y in zip(a, b))


def samples(dots, width, height, size):
    """The colors of every STEPth dot"""
    return [bytes(dots[i:i + 3]) for y in range(STEP // 2, height, STEP) for i in [(y * width + x) * size for x in range(STEP // 2, width, STEP)]]


def to_text(colors):
    """`ff0000*9 00ff00` is nine times red and once green."""
    runs = [(color, len(list(same_ones))) for color, same_ones in itertools.groupby(colors)]
    return ' '.join(color.hex() + (f'*{count}' if count > 1 else '') for color, count in runs)


def from_text(text): return [bytes.fromhex(run[:6]) for run in text.split() for _ in range(int(run[7:] or 1))]


if __name__ == '__main__':
    cases = [json.loads(line) for line in open(sys.argv[2])]
    wrong = 0
    asked = [(c['page'].encode(), c['width'], c['height'], c.get('across', 0), c.get('down', 0), c.get('what', 0)) for c in cases]
    for case, (full, _, _, dots) in zip(cases, paint(sys.argv[1], asked)):
        good = not full
        if 'colors' in case: good = good and all(map(same, [color[::-1] for color in samples(dots, case['width'], case['height'], 4)], from_text(case['colors'])))
        else: good = good and zlib.crc32(dots) == case['sum']
        if not good:
            wrong += 1
            if wrong < 10: print(case['page'])
    print(f'{len(cases)} pages, {wrong} wrong')
