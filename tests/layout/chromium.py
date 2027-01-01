"""Asks Chromium where everything in a page is. Needs `chromium` and fontTools, so it isn't a part of `cargo test`.
Usage: chromium.py PROGRAM WIDTHS SEED PAGES [FILE]   compares random pages. Into the file go those on which both agree, for layout.py. That's how random.txt was made.
       chromium.py PROGRAM WIDTHS pages FILES...      compares pages in files. `own` instead of the files: those in PAGES, and writes own.txt.
PROGRAM is made from show.pwny, and WIDTHS from widths.pwny."""
import base64, json, os, random, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

SCRIPT = r'''<!doctype html><meta charset=utf-8><body><script>
const mono = /mono|courier|consol|menlo| code/i, serif = /^"?(times|georgia|(ui-)?serif)/i;
function isMono(text) {
  for (const name of text.split(', ')) {
    if (mono.test(name)) return true;
    if (serif.test(name) || /^(arial|helvetica|verdana|sans-serif|system-ui|ui-sans-serif|cursive|fantasy|math)$/i.test(name)) return false;
  }
  return false;
}
const wait = ms => new Promise(good => setTimeout(good, ms));
async function show(page, width, height) {
  const frame = document.createElement('iframe');
  frame.style.cssText = `border:0;width:${width}px;height:${height}px`;
  document.body.append(frame);
  const d = frame.contentDocument, w = frame.contentWindow;
  const loaded = new Promise(good => { frame.onload = good; setTimeout(good, 3000); });
  d.open(); d.write(page); d.close();
  await loaded;
  // Without a background, Chromium doesn't keep boxes in lines, and then their areas are something else. Our lists that scroll show no bars.
  const extra = new w.CSSStyleSheet();
  extra.replaceSync(':not(textarea) { scrollbar-width: none !important } :not(html, body, button, input, select, textarea, meter, progress) { background-color: #00000001 !important }');
  d.adoptedStyleSheets = [extra];
  // Letters that are as wide as ours
  const all = [...d.querySelectorAll('*')], fonts = {};
  const wanted = all.map(e => {
    const s = w.getComputedStyle(e), size = parseFloat(s.fontSize), whole = Math.min(128, Math.max(1, Math.round(size)));
    const style = (s.fontWeight >= 600 ? 1 : 0) + (isMono(s.fontFamily) ? 2 : 0), name = `F${Math.round(size * 1000)}_${style}`;
    fonts[name] = [whole, style, size];
    return [e, name, size];
  });
  for (const [name, [whole, style, size]] of Object.entries(fonts)) {
    if (size == 0) continue;
    const font = new w.FontFace(name, `url(file://FONTS/F${whole}_${style}.ttf)`, {sizeAdjust: whole / size * 100 + '%', weight: '1 1000'});
    d.fonts.add(font);
    await font.load();
  }
  for (const [e, name, size] of wanted) {
    e.style.setProperty('font-size', size + 'px', 'important');
    e.style.setProperty('font-family', name, 'important');
    e.style.setProperty('font-synthesis', 'none', 'important');
  }
  await d.fonts.ready;
  const out = [], box = r => [r.left, r.top, r.width, r.height].map(x => Math.round(x * 64) / 64), range = d.createRange();
  const walk = d.createTreeWalker(d, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    // The insides of a drawing come with step 40.
    if ((node.nodeType == 1 ? node : node.parentNode).ownerSVGElement) { out.push([node.localName || '#', []]); continue; }
    if (node.nodeType == 1) { out.push([node.localName, node.getClientRects().length ? [box(node.getBoundingClientRect())] : []]); continue; }
    if (node.parentNode.localName != 'summary' && node.parentNode.closest && node.parentNode.closest('details:not([open])')) { out.push(['#', []]); continue; }
    range.selectNodeContents(node);
    out.push(['#', [...range.getClientRects()].map(box).filter(r => r[2] > 0)]);
  }
  frame.remove();
  return out;
}
async function all() {
  const out = [];
  for (const [page, width, height] of PAGES) out.push(await show(page, width, height));
  const bytes = new TextEncoder().encode(JSON.stringify(out));
  let text = '';
  for (let i = 0; i < bytes.length; i += 30000) text += String.fromCharCode(...bytes.subarray(i, i + 30000));
  document.body.textContent = '';
  const pre = document.createElement('pre');
  pre.textContent = 'data' + btoa(text) + '*';
  document.body.append(pre);
}
all();
</script>'''
FONTS = None


def ask_some(cases):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        page = SCRIPT.replace('FONTS', FONTS)
        page = re.sub(r'\bPAGES\b', lambda _: json.dumps(cases).replace('<', r'\u003c'), page)
        with open(folder + '/pages.html', 'w') as file: file.write(page)
        out = subprocess.run(['chromium', '--headless', '--disable-gpu', '--allow-file-access-from-files', '--blink-settings=preferredColorScheme=1', f'--user-data-dir={folder}/user',
                              '--virtual-time-budget=900000', '--dump-dom', f'file://{folder}/pages.html'], capture_output=True, text=True, timeout=300).stdout
    return json.loads(base64.b64decode(re.search('<pre>data(.*?)[*]', out)[1]))


def ask_chromium(cases):
    """Where everything is, for cases of (page, width, height). A few browsers work at once."""
    with ThreadPoolExecutor(6) as pool: return sum(pool.map(ask_some, [cases[i:i + 50] for i in range(0, len(cases), 50)]), [])


def use_fonts(widths):
    global FONTS
    FONTS = os.path.dirname(os.path.abspath(widths)) + '/layout_fonts'
    if not os.path.exists(FONTS + '/F128_3.ttf'):
        from fonts import make_fonts
        make_fonts(widths, FONTS)


def wrong_ones(program, cases):
    answers = ask(program, [(page.encode(), width, height, MEMORY, 0) for page, width, height in cases])
    return [(differences(ours, theirs) or [None])[0] for theirs, (_, _, ours) in zip(ask_chromium(cases), answers)]


ROUNDS = int(os.environ.get('ROUNDS', 12))


def shrink(program, case, name):
    """Leaves out parts of a page, as long as something is still wrong."""
    size = case[1:]
    def parts(page): return re.findall(r'<[^ >]*|(?<=style=")[^";]*;?|[^";<>]+;|[^<\s>]+|\s+|.', page)
    length = max(1, len(parts(case[0])) // 2)
    for _ in range(ROUNDS):
        cut = parts(case[0])
        smaller = [(''.join(cut[:i] + cut[i + length:]), *size) for i in range(0, len(cut), length)]
        smaller = [one for one in dict.fromkeys(smaller) if len(one[0]) > 15 and one[0].startswith('<!doctype html>') == case[0].startswith('<!doctype html>')]
        good = [one for one, wrong in zip(smaller, wrong_ones(program, smaller)) if wrong]
        if good: case = min(good, key=lambda one: len(one[0]))
        elif length == 1: break
        # In short steps at first, since most pages still have a lot that doesn't matter
        if not good or length > len(parts(case[0])) // 2: length = max(1, length // 2)
    return case


def compare(program, cases, shrinks=10):
    """Prints where we differ from Chromium, and gives back the pages where we don't, for a file."""
    agreed, different = [], []
    for case, theirs, (full, _, ours) in zip(cases, ask_chromium(cases), ask(program, [(page.encode(), width, height, MEMORY, 0) for page, width, height in cases])):
        found = differences(ours, theirs)
        if found or full: different.append((case, full, found))
        else: agreed.append(dict(page=case[0], width=case[1], height=case[2], places=theirs))
    different.sort(key=lambda one: len(one[0][0]))
    with ThreadPoolExecutor(5) as pool: small = list(pool.map(lambda one: shrink(program, one[0], one[2][0][1]) if one[2] else one[0], different[:shrinks]))
    for (_, full, found), case in zip(different, small):
        print(case, 'full' if full else '', *(wrong_ones(program, [case]) if found else []), sep='\n    ')
    print(len(cases), 'pages,', len(different), 'different')
    return agreed


if __name__ == '__main__':
    from layout import MEMORY, ask, differences
    from pages import PAGES, random_page
    program = sys.argv[1]
    use_fonts(sys.argv[2])
    if sys.argv[3] == 'pages':
        cases = [(open(path, encoding='utf-8', errors='replace').read(), 1000, 700) for path in sys.argv[4:]]
        for path, case, theirs, (full, used, ours) in zip(sys.argv[4:], cases, ask_chromium(cases), ask(program, [(case[0].encode(), 1000, 700, 1 << 28, 0) for case in cases])):
            found = differences(ours, theirs)
            print(path, len(theirs), 'places,', len(found), 'different,', 'full' if full else '', used, 'bytes', *found[:int(os.environ.get('SHOW', 5))], sep='\n    ')
        sys.exit()
    if sys.argv[3] == 'own':
        cases = [(page, 800, 600) for page in PAGES]
        file = HERE + '/own.txt'
    else:
        chance = random.Random(int(sys.argv[3]))
        cases = [random_page(chance) for _ in range(int(sys.argv[4]))]
        file = sys.argv[5] if len(sys.argv) > 5 else None
    agreed = compare(program, cases, int(os.environ.get('SHOW', 10)))
    if file:
        with open(file, 'w') as out:
            for case in agreed: out.write(json.dumps(case, ensure_ascii=False, separators=(',', ':')) + '\n')
