"""Reads the tests that all browsers share (shared/) and ours (own.dat, and random.dat from chromium.py), and compares their trees with those of os/html.pwny.
Usage: trees.py PROGRAM FILES..."""
import re, struct, subprocess, sys, threading

MEMORY = 1 << 20


def ask(program, cases):
    """Sends cases of (element, memory, page), and gives back the trees."""
    child = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    def send():
        try:
            for i, (context, memory, page) in enumerate(cases):
                child.stdin.write(context.lower().encode().ljust(32, b'\0') + struct.pack('<3Q', i * 7919 + 1, memory, len(page)) + page)
            child.stdin.write(b'!' * 32)
            child.stdin.close()
        except BrokenPipeError: pass
    threading.Thread(target=send, daemon=True).start()
    trees = []
    for context, _, page in cases:
        size = child.stdout.read(8)
        if len(size) < 8: sys.exit(f'the program ended at {page[:2000]!r} {context}')
        trees.append(child.stdout.read(struct.unpack('<Q', size)[0]).decode('utf-8', 'replace'))
    assert child.wait() == 0
    return trees


def plain(tree):
    """We keep all names in small letters, also those of SVG, and attributes in the order of the page."""
    lines, group = [], []
    for line in tree.split('\n'):
        attribute = re.match(r'(\| +)([^"<| ][^"=]*?)(=".*)', line, re.S) if line.startswith('|') else None
        if attribute:
            group.append(attribute[1] + re.sub('^(xlink|xml|xmlns) ', r'\1:', attribute[2]).lower() + attribute[3])
            continue
        lines += sorted(group)
        group = []
        lines.append(line.lower() if re.match(r'\| +<(svg|math) [^ ]*>$', line) else line)
    return '\n'.join(lines + sorted(group)).rstrip('\n')


def read_tests(path):
    for test in re.split(r'\n\n(?=#data\n)|\n\n(?=#description)', open(path, encoding='utf-8', newline='').read().strip('\n') + '\n'):
        parts, name = {}, None
        for line in test.split('\n'):
            if line in ('#data', '#errors', '#new-errors', '#document-fragment', '#document', '#script-off', '#script-on', '#description') and name != '#document':
                name = line
                parts[name] = []
            else: parts[name].append(line)
        # Browsers show the chosen option once more in here, but that isn't a part of reading a page.
        if '#script-on' not in parts and '<selectedcontent>' not in ''.join(parts['#data']):
            yield '\n'.join(parts['#data']), parts.get('#document-fragment', [''])[0], '\n'.join(parts['#document']).rstrip('\n')


if __name__ == '__main__':
    tests = [(path.split('/')[-1], *test) for path in sys.argv[2:] for test in read_tests(path)]
    trees = ask(sys.argv[1], [(context, MEMORY, page.encode('utf-8', 'surrogatepass')) for _, page, context, _ in tests])
    wrong = 0
    for (name, page, context, want), got in zip(tests, trees):
        # The shared tests don't say anything about old pages, but random.dat does.
        if name not in ('random.dat', 'own.dat'): got = got.removeprefix('quirks\n')
        if plain(got) != plain(want):
            wrong += 1
            print(f'---- {name} {context}\n{page}\n-- wanted\n{want}\n-- got\n{got}')
    print(len(tests), 'pages,', wrong, 'wrong')
    sys.exit(wrong > 0)
