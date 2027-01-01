"""Compares how pages are drawn with Chromium. Needs `chromium`, `convert` and numpy, so it isn't a part of `cargo test`.
Usage: paint_chromium.py PROGRAM SEED PAGES [FILE]   Into the file go the pages on which both agree, for paint.py. That's how painted.txt was made.
PROGRAM is made from paint.pwny. The pages have no text, since the letters are others. So this is about backgrounds, borders, corners, what is cut off, and what is in front."""
import json, os, random, subprocess, sys, tempfile
import numpy
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint import NEAR, paint, same, samples, to_text

W, H = 320, 240
COLORS = 'red green blue orange teal purple navy maroon olive #8cf #fc8 #ccc #444 #0008 rgb(255_0_0/.5) lime'.split()


def style(c, depth):
    """A random style for a box"""
    out = []
    def maybe(chance, *texts):
        if c.random() < chance: out.append(c.choice(texts))
    color = lambda: c.choice(COLORS).replace('_', ' ')
    px = lambda a, b: f'{c.randint(a, b)}px'
    maybe(.8, 'background:' + color())
    maybe(.9, 'width:' + px(10, 200), 'width:' + px(10, 90), f'width:{c.randint(10, 100)}%')
    maybe(.8, 'height:' + px(5, 100))
    maybe(.3, 'margin:' + px(0, 15), f'margin-left:{px(-20, 30)}', f'margin-top:{px(-20, 20)}')
    maybe(.3, 'padding:' + px(1, 15))
    if c.random() < .4:
        kind = c.choice('solid solid solid double inset outset groove ridge'.split())
        out.append(c.choice([f'border:{px(1, 9)} {kind} {color()}', f'border-{c.choice(["left", "top", "right", "bottom"])}:{px(1, 12)} {kind} {color()}',
                             f'border:{px(2, 9)} {kind};border-color:{color()} {color()}', f'border:{kind};border-width:{px(0, 9)} {px(0, 9)} {px(0, 9)};border-color:{color()}']))
    maybe(.25, 'border-radius:' + px(2, 30), 'border-radius:50%', f'border-radius:{px(0, 30)} {px(0, 30)} 0 {px(0, 90)}')
    maybe(.3, 'overflow:hidden', 'overflow:hidden', 'overflow:clip')
    maybe(.15, 'float:left', 'float:right')
    maybe(.1, 'display:inline-block', 'display:flex', 'display:flow-root')
    maybe(.12, f'opacity:{c.choice([0, .5, .25, .8])}')
    maybe(.06, 'visibility:hidden', 'visibility:visible')
    if c.random() < .4:
        out.append('position:' + c.choice(['relative', 'absolute', 'absolute', 'relative', 'fixed', 'sticky']))
        maybe(.7, f'left:{px(-10, 120)}', f'right:{px(-10, 80)}')
        maybe(.7, f'top:{px(-10, 90)}', f'bottom:{px(-10, 60)}')
        maybe(.5, f'z-index:{c.randint(-2, 3)}')
    text = ';'.join(out)
    # Round corners don't cut off what is inside yet, and where two colors meet in one, Chromium draws another line between them.
    if 'radius' in text:
        out = [x for x in out if not x.startswith('overflow') and not ('border:' in x and any(w in x for w in ('inset', 'outset', 'groove', 'ridge', ';border-color')))]
        text = ';'.join(out)
    return text if 'sticky' not in text else ';'.join(x for x in text.split(';') if not x.startswith(('left', 'right', 'bottom')))


def boxes(c, depth):
    out = ''
    for _ in range(c.choice([1, 1, 2, 3]) if depth else c.randint(2, 4)):
        if c.random() < .06 and depth:
            cells = lambda: ''.join(f'<td style="{";".join(x for x in style(c, 9).split(";") if not x.startswith(("position", "float", "display", "opacity", "visib", "over", "border-ra")))};padding:{c.randint(3, 15)}px">' for _ in range(3))
            collapse = c.choice(['border-collapse:collapse', 'border-spacing:5px'])
            rows = ''.join(f'<tr style="background:{c.choice(COLORS).replace("_", " ") if c.random() < .5 else "none"}">{cells()}' for _ in range(2))
            out += f'<table style="{collapse}">{rows}</table>'
            continue
        out += f'<div style="{style(c, depth)}">{boxes(c, depth + 1) if depth < 4 and c.random() < .7 else ""}</div>'
    return out


def page(c):
    body = ';'.join(x for x in ['background:' + c.choice(COLORS).replace('_', ' ') if c.random() < .3 else '', 'margin:0' if c.random() < .5 else '', 'overflow:hidden' if c.random() < .1 else '', 'font-size:0'] if x)
    # Without letters, whose size isn't the same
    return f'<!doctype html><body style="{body}">{boxes(c, 0)}'


def ask_chromium(pages):
    """Pictures of pages, all in one screenshot"""
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        frames = ''.join(f'<iframe style="position:absolute;border:0;left:0;top:{i * H}px;width:{W}px;height:{H}px" scrolling=no srcdoc="{p.replace("&", "&amp;").replace(chr(34), "&quot;")}"></iframe>' for i, p in enumerate(pages))
        with open(folder + '/p.html', 'w') as out: out.write('<!doctype html><body style="margin:0">' + frames)
        subprocess.run(['chromium', '--headless', '--disable-gpu', '--hide-scrollbars', f'--user-data-dir={folder}/user', f'--window-size={max(W, 500)},{H * len(pages)}', '--virtual-time-budget=9000',
                        f'--screenshot={folder}/p.png', f'file://{folder}/p.html'], capture_output=True, timeout=300)
        subprocess.run(['convert', folder + '/p.png', '-crop', f'{W}x{H * len(pages)}+0+0', '+repage', '-depth', '8', folder + '/p.ppm'], check=True)
        dots = open(folder + '/p.ppm', 'rb').read()[-W * H * len(pages) * 3:]
    for i in range(len(pages)): yield dots[i * W * H * 3:(i + 1) * W * H * 3]


def compare(program, pages):
    parts = [pages[i:i + 25] for i in range(0, len(pages), 25)]
    with ThreadPoolExecutor(5) as pool: theirs = [dots for part in pool.map(lambda part: list(ask_chromium(part)), parts) for dots in part]
    for one, dots, (full, _, _, ours) in zip(pages, theirs, paint(program, [(p.encode(), W, H, 0, 0, 0) for p in pages])):
        mine = numpy.frombuffer(ours, numpy.uint8).reshape(H, W, 4)[:, :, 2::-1].astype(int)
        other = numpy.frombuffer(dots, numpy.uint8).reshape(H, W, 3).astype(int)
        # The edge of a round corner can be a bit different, but not outside of the colors around it.
        around = numpy.stack([numpy.roll(other, (i, k), axis=(0, 1)) for i in (-1, 0, 1) for k in (-1, 0, 1)]) if 'radius' in one else other[None]
        y, x = numpy.nonzero(((mine < around.min(axis=0) - NEAR) | (mine > around.max(axis=0) + NEAR)).any(axis=2))
        yield one, mine, dots, other, list(zip(x.tolist(), y.tolist()))


if __name__ == '__main__':
    c = random.Random(int(sys.argv[2]))
    pages = [page(c) for _ in range(int(sys.argv[3]))]
    good = []
    bad = []
    # A few dots at round corners may differ more than we allow.
    for found in compare(sys.argv[1], pages): (bad if len(found[4]) > W * H // 1000 else good).append(found)
    bad.sort(key=lambda b: len(b[0]))
    for one, mine, _, other, wrong in bad[:int(os.environ.get('SHOW', 8))]: print(one, len(wrong), *[((x, y), mine[y, x].tolist(), other[y, x].tolist()) for x, y in wrong[::len(wrong) // 3]], sep='\n    ')
    print(len(pages), 'pages,', len(bad), 'different')
    if len(sys.argv) > 4:
        with open(sys.argv[4], 'w') as out:
            for one, mine, dots, *_ in good:
                theirs = samples(dots, W, H, 3)
                # paint.py allows nothing at round corners, so those with a dot there stay out.
                if all(map(same, samples(mine.astype(numpy.uint8).tobytes(), W, H, 3), theirs)): out.write(json.dumps(dict(page=one, width=W, height=H, colors=to_text(theirs)), separators=(',', ':')) + '\n')
