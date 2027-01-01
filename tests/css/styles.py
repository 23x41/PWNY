"""Asks tests/css/show.pwny for the styles of pages, and compares them with those of Chromium, which chromium.py wrote into random.txt and own.txt.
Usage: styles.py PROGRAM FILES..."""
import json, os, re, struct, subprocess, sys, threading, urllib.parse

sys.path.insert(0, os.path.dirname(__file__) + '/../../os')
MEMORY = 1 << 24
NAMES = open(os.path.dirname(os.path.abspath(__file__)) + '/../../os/css_names.py').read()
PROPERTIES = [line.split('|')[0].strip() for line in re.search('LONG = """(.*?)"""', NAMES, re.S)[1].strip().split('\n')]
COLORS = [name for name in PROPERTIES if name == 'color' or name.endswith('-color')]
# What Chromium calls a little different
WORDS = {'-webkit-box': 'flex', '-webkit-inline-box': 'inline-flex', '-webkit-inline-flex': 'inline-flex', 'bold': 'decimal', 'red': 'decimal', 'oblique': 'italic', '-webkit-auto': 'start', 'fill-available': 'stretch', '-webkit-fill-available': 'stretch', 'last baseline': 'last-baseline', 'repeat no-repeat': 'repeat-x', 'no-repeat repeat': 'repeat-y'}


def ask(program, cases, seed=1):
    """Sends cases of (page, sheet, width, height, memory). For each, gives back whether the memory was too small, how much was used, and the styles: a list of (element, before, after)."""
    child = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    def send():
        try:
            for page, sheet, width, height, memory in cases:
                child.stdin.write(struct.pack('<6Q', seed, memory, width, height, len(page), len(sheet)) + page + sheet)
            child.stdin.write(bytes(48))
            child.stdin.close()
        except BrokenPipeError: pass
    threading.Thread(target=send, daemon=True).start()
    for page, sheet, *_ in cases:
        head = child.stdout.read(24)
        if len(head) < 24:
            print(f'the program ended at {page[:3000]!r} {sheet[:3000]!r}', file=sys.stderr, flush=True)
            # The thread above may still wait to send something, and would never let Python end.
            os._exit(1)
        full, used, size = struct.unpack('<3Q', head)
        data, at, styles = child.stdout.read(size), 0, []
        def one():
            nonlocal at
            values = []
            for _ in PROPERTIES:
                length = data[at] | data[at + 1] << 8
                values.append(data[at + 2:at + 2 + length].decode('utf-8', 'replace'))
                at += 2 + length
            return values
        while at < size:
            kinds = data[at]
            at += 1
            styles.append([one(), one() if kinds & 2 else None, one() if kinds & 4 else None])
        yield full, used, styles
    assert child.wait() == 0


def rgb(text):
    """Red, green, blue and how much it covers, each from 0 to 255"""
    numbers = [float(n) for n in re.findall(r'-?[\d.]+(?:e-?\d+)?', text)]
    return numbers[:3] + [(numbers + [1])[3] * 255]


def same(name, ours, theirs):
    if ours == theirs: return True
    if name in COLORS:
        a, b = rgb(ours), rgb(theirs)
        return all(abs(x - y) < 1.01 for x, y in zip(a, b))
    # Chromium begins with Times, and we only have letters without feet.
    if name == 'font-family': return (ours == 'monospace') == (theirs == 'monospace')
    if name == 'content' and theirs == 'none': theirs = 'normal'
    if 'url(' in theirs: theirs = re.sub(r'url\("(.*?)"\)', lambda m: 'url(' + urllib.parse.unquote(m[1]).split('/')[-1] + ')', theirs)
    if name == 'content': ours, theirs = ours.replace('" "', ''), re.sub(r' / ".*"$', '', theirs)
    if name.startswith('background-') and not theirs.startswith(('calc', 'min', 'max', 'clamp')): theirs = theirs.split(', ')[0]
    if 'position' in name: ours, theirs = (re.sub('^0%$', '0px', text) for text in (ours, theirs))
    theirs = theirs.replace(' 10deg', '')
    ours, theirs = WORDS.get(ours, ours), WORDS.get(theirs, theirs)
    if 'radius' in name: theirs = theirs.split(' ')[0] if '(' not in theirs else theirs
    if name.endswith('-spacing') or name == 'text-indent': theirs = theirs.replace('normal', '0px')
    if '(' in theirs + ours and re.fullmatch(r'(calc|min|max|clamp)\(.*', theirs): return all(abs(amount(ours, whole) - amount(theirs, whole)) < 0.02 for whole in (1, 137, 1000, 10000, -50))
    number = r'-?\d+\.?\d*(?:e[-+]?\d+)?'
    if re.sub(number, '#', ours) != re.sub(number, '#', theirs): return False
    return all(abs(float(x) - float(y)) <= max(0.011, abs(float(y)) * 0.001) or float(x) == 1e8 < float(y) for x, y in zip(re.findall(number, ours), re.findall(number, theirs)))


def amount(text, whole):
    """How many pixels a calculation is, if 100% are `whole`"""
    text = re.sub(r'([\d.]+(?:e[-+]?\d+)?)%', lambda m: f'({m[1]}*{whole / 100})', text.replace('px', '')).replace('calc', '')
    try: return eval(text, {'min': min, 'max': max, 'clamp': lambda a, b, c: max(a, min(b, c))})
    except Exception: return float('nan')


def differences(ours, theirs):
    """Places where two lists of styles differ: (number of the element, which part, property, ours, theirs)"""
    if len(ours) != len(theirs): return [(0, 0, 'elements', len(ours), len(theirs))]
    found = []
    for i, (a, b) in enumerate(zip(ours, theirs)):
        for part in range(3):
            if (a[part] is None) != (b[part] is None): found.append((i, part, 'exists', a[part] is not None, b[part] is not None))
            elif a[part]: found += [(i, part, name, x, y) for name, x, y in zip(PROPERTIES, a[part], b[part]) if name != 'mask-image' and y != '?' and not same(name, x, y)]
    return found


# ---- Files with pages and their styles ----

def pack(styles):
    """Only what differs from the element before"""
    lines, before = [], [''] * len(PROPERTIES)
    for parts in styles:
        for part, values in enumerate(parts):
            if values is None: continue
            lines.append([part, {i: value for i, value in enumerate(values) if value != before[i]}])
            before = values
    return lines


def unpack(lines):
    styles, before = [], [''] * len(PROPERTIES)
    for part, changes in lines:
        before = [changes.get(str(i), value) for i, value in enumerate(before)]
        if part == 0: styles.append([before, None, None])
        else: styles[-1][part] = before
    return styles


if __name__ == '__main__':
    cases = [json.loads(line) for path in sys.argv[2:] for line in open(path)]
    wrong = 0
    answers = ask(sys.argv[1], [(case['page'].encode(), case['sheet'].encode(), case['width'], case['height'], MEMORY) for case in cases])
    for case, (full, _, styles) in zip(cases, answers):
        found = differences(styles, unpack(case['styles']))
        if found or full:
            wrong += 1
            print(f"---- {case['page']}\n-- {case['sheet']}\n{found[:5]}")
    print(len(cases), 'pages,', wrong, 'wrong')
    sys.exit(wrong > 0)
