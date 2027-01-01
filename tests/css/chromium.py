"""Makes random pages with style sheets, and compares our styles with those of Chromium. Needs `chromium`, so it isn't a part of `cargo test`.
Usage: chromium.py PROGRAM SEED PAGES [FILE]   Into the file go the pages on which both agree, for styles.py. That's how random.txt was made.
       chromium.py PROGRAM pages FILES...      compares pages in files. `own` instead of the files: those in PAGES, with the styles for own.txt."""
import base64, json, os, random, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from styles import COLORS, MEMORY, PROPERTIES, ask, differences, pack
from pages import random_page

SCRIPT = r'''<!doctype html><meta charset=utf-8><body><script>
const canvas = document.createElement('canvas').getContext('2d', {willReadFrequently: true});
function color(text) {
  if (text.startsWith('rgb')) return text;
  const cover = (text.match(/\/ ([\d.]+)/) || [0, 1])[1];
  canvas.fillStyle = text.replace(/ \/ [\d.]+/, '');
  canvas.fillRect(0, 0, 1, 1);
  const [r, g, b] = canvas.getImageData(0, 0, 1, 1).data;
  return `rgba(${r}, ${g}, ${b}, ${cover})`;
}
const mono = /mono|courier|consol|menlo| code/i, serif = /^"?(times|georgia|(ui-)?serif)/i;
function family(text) {
  for (const name of text.split(', ')) {
    if (mono.test(name)) return 'monospace';
    if (serif.test(name)) return 'serif';
    if (/^(arial|helvetica|verdana|sans-serif|system-ui|ui-sans-serif|cursive|fantasy|math)$/i.test(name)) return 'sans-serif';
  }
  return 'sans-serif';
}
function value(name, map, style) {
  if (COLORS.includes(name)) return color(style.getPropertyValue(name));
  if (name == 'font-family') return family(style.fontFamily);
  if (name.startsWith('-pwny-')) {
    const size = style.backgroundSize.split(', ')[0];
    return size.includes('(') ? '?' : size.split(' ')[name.endsWith('width') ? 0 : 1] || 'auto';
  }
  const plain = style.getPropertyValue(name);
  if (!map) return /^(content|display|font-size|font-weight|font-style|position|float|white-space|border-.*-style|visibility|text-.*-line|list-.*)$/.test(name) ? plain : '?';
  const own = map.get(name);
  return own === null || own === undefined ? plain : own.toString() || plain;
}
async function show(page, sheet, width, height) {
  const frame = document.createElement('iframe');
  frame.style.cssText = `border:0;width:${width}px;height:${height}px`;
  document.body.append(frame);
  const d = frame.contentDocument, w = frame.contentWindow;
  const loaded = new Promise(good => { frame.onload = good; setTimeout(good, 3000); });
  const address = 'data:text/css;charset=utf-8,' + encodeURIComponent(sheet).replace(/[()'*!]/g, sign => '%' + sign.charCodeAt(0).toString(16));
  d.open(); d.write(page.replaceAll('SHEET', address)); d.close();
  await loaded;
  const styles = [];
  for (const e of d.querySelectorAll('*')) {
    const one = (map, style) => PROPERTIES.map(name => value(name, map, style));
    const parts = [one(e.computedStyleMap(), w.getComputedStyle(e))];
    for (const pseudo of ['::before', '::after']) {
      const style = w.getComputedStyle(e, pseudo);
      parts.push(['none', 'normal', ''].includes(style.content) || style.display == 'none' ? null : one(null, style));
    }
    styles.push(parts);
  }
  frame.remove();
  return styles;
}
async function all() {
  const out = [];
  for (const [page, sheet, width, height] of PAGES) out.push(await show(page, sheet, width, height));
  const bytes = new TextEncoder().encode(JSON.stringify(out));
  let text = '';
  for (let i = 0; i < bytes.length; i += 30000) text += String.fromCharCode(...bytes.subarray(i, i + 30000));
  document.body.textContent = '';
  const pre = document.createElement('pre');
  pre.textContent = 'data' + btoa(text) + 'end';
  document.body.append(pre);
  document.title = 'done';
}
all();
</script>'''


def ask_some(cases):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        page = SCRIPT
        for name, what in (('PROPERTIES', PROPERTIES), ('COLORS', COLORS), ('PAGES', cases)):
            page = re.sub(rf'\b{name}\b', lambda _: json.dumps(what).replace('<', r'\u003c'), page)
        with open(folder + '/pages.html', 'w') as file: file.write(page)
        out = subprocess.run(['chromium', '--headless', '--disable-gpu', '--blink-settings=preferredColorScheme=1', f'--user-data-dir={folder}/user', '--virtual-time-budget=900000', '--dump-dom', f'file://{folder}/pages.html'],
                             capture_output=True, text=True, timeout=300).stdout
    return json.loads(base64.b64decode(re.search('<pre>data(.*?)end', out)[1]))


def ask_chromium(cases):
    """The styles for cases of (page, sheet, width, height). A few browsers work at once."""
    with ThreadPoolExecutor(4) as pool: return sum(pool.map(ask_some, [cases[i:i + 100] for i in range(0, len(cases), 100)]), [])


def wrong_ones(program, cases):
    """The first difference in each case, as (property, ours, theirs), or None"""
    answers = ask(program, [(page.encode(), sheet.encode(), width, height, MEMORY) for page, sheet, width, height in cases])
    return [(differences(ours, theirs) or [None])[0] for theirs, (_, _, ours) in zip(ask_chromium(cases), answers)]


def shrink(program, case, name):
    """Leaves out parts of a page, as long as the same property is wrong."""
    def parts(text): return re.findall(r'<[^>]*>|[^<{};]*[{};]|[^<{};]+|.', text, re.S)
    for _ in range(5):
        page, sheet, *size = case
        smaller = []
        for which, text in enumerate((page, sheet)):
            cut = parts(text)
            for length in {1, 2, max(1, len(cut) // 5), max(1, len(cut) // 2)}:
                for i in range(0, len(cut), max(1, length // 2)):
                    less = ''.join(cut[:i] + cut[i + length:])
                    smaller.append((less, sheet, *size) if which == 0 else (page, less, *size))
        good = [one for one, wrong in zip(smaller, wrong_ones(program, smaller)) if wrong and wrong[2] == name]
        if not good: return case
        case = min(good, key=lambda one: len(one[0]) + len(one[1]))
    return case


def compare(program, cases, shown=40, shrinks=10):
    """Prints where we differ from Chromium, and gives back the pages where we don't, for a file."""
    theirs = ask_chromium(cases)
    agreed, kinds, different = [], {}, 0
    for case, styles, (full, _, ours) in zip(cases, theirs, ask(program, [(page.encode(), sheet.encode(), width, height, MEMORY) for page, sheet, width, height in cases])):
        found = differences(ours, styles)
        if not found and not full:
            agreed.append(dict(page=case[0], sheet=case[1], width=case[2], height=case[3], styles=pack(styles)))
            continue
        different += 1
        for one in found[:8]: kinds.setdefault(one[2:], []).append((one, case))
    worst = [(len(found), *min(found, key=lambda each: len(each[1][0]) + len(each[1][1]))) for _, found in sorted(kinds.items(), key=lambda kind: -len(kind[1]))[:shown]]
    with ThreadPoolExecutor(4) as pool: small = list(pool.map(lambda each: shrink(program, each[2], each[1][2]), worst[:shrinks])) + [(page[:200], sheet[:200]) for _, _, (page, sheet, *_) in worst[shrinks:]]
    for (times, one, _), case in zip(worst, small): print(times, 'times', one[2], 'is', one[3], 'instead of', one[4], f'in element {one[0]}, part {one[1]} of', case)
    print(len(cases), 'pages,', different, 'different')
    return agreed


if __name__ == '__main__':
    program = sys.argv[1]
    if sys.argv[2] == 'pages':
        cases = [(open(path, encoding='utf-8', errors='replace').read(), '', 800, 600) for path in sys.argv[3:]]
        compare(program, cases, 200, 0 if sum(len(case[0]) for case in cases) > 5000 else 10)
        sys.exit()
    if sys.argv[2] == 'own':
        from pages import PAGES
        cases = [(page if isinstance(page, tuple) else (page, '')) + (800, 600) for page in PAGES]
        file = os.path.dirname(os.path.abspath(__file__)) + '/own.txt'
    else:
        chance = random.Random(int(sys.argv[2]))
        cases = [random_page(chance) for _ in range(int(sys.argv[3]))]
        file = sys.argv[4] if len(sys.argv) > 4 else None
    agreed = compare(program, cases)
    if file:
        with open(file, 'w') as out:
            for case in agreed: out.write(json.dumps(case, ensure_ascii=False) + '\n')
