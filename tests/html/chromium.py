"""Makes random pages, and compares our trees with those of Chromium. Needs `chromium`, so it isn't a part of `cargo test`.
Usage: chromium.py PROGRAM SEED PAGES [FILE]. Into the file go the pages on which both agree, for trees.py. That's how random.dat was made."""
import json, os, random, re, subprocess, sys, tempfile

sys.path.insert(0, os.path.dirname(__file__))
from trees import ask, plain

TAGS = '''a b i em font nobr p div span ul ol li dl dt dd h1 h2 table tbody thead tr td th caption colgroup col select option optgroup button form input textarea
title style script svg math mi mo mtext annotation-xml foreignObject desc br hr img pre template ruby rb rt rp rtc object marquee applet body html head frameset frame
noframes noscript center address section xmp iframe plaintext foo image meta link base param details summary dialog listing embed wbr a b p table td tr div'''.split()
ATTRIBUTES = ['class=x', 'id="a b"', "href='?a=1&copy=2&amp;b'", 'x', 'x=1 x=2', 'encoding="text/html"', 'type=hidden', 'color=red', '/', '="', 'a=b/', 'href=&notin;&not',
              'n\0m=\0', 'c="\0\r\n"', 'X=Y']
TEXTS = ['x', ' ', '\n', 'text &amp; more', '&copy', '&notit;', '&#150;', '&#x1F600;', '&#0;', '\0', ' a b ', '&', '<', '</', '</>', '<!', '<!-- c -->', '<!--', '-->', '--!>',
         '<!--->', '<![CDATA[x]]>', '<![CDATX[x]]>', ']]>', '<!doctype html>', '<?a b?>', '<3', '>', '"', "'", '\r\n', 'a\rb\n\r\r\nc', 'é', '&nGt;', '&#xd800;', '&#12a;', '&#x1g;',
         '&#x;', '&#1114112;', '&#xA', '<!-- <script> -->', '<!-- \0 -->', '<n\0m>', '<a', '</b', '<!-- a -- b --!>', '</ x>', '</p x="y">', '<?xml a?>', '<?a']
TYPES = ['', '<!doctype html>', '<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN">',
         '<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">', '<!DOCTYPE html PUBLIC "-//IETF//DTD HTML 2.0//EN" "x">',
         "<!doctype html system 'about:legacy-compat' x>", '<!doctype\0>', '<!doctype html public "a>', '<!doctype html public x>', '<!doctype html system "http://www.ibm.com/data/dtd/v11/ibmxhtml1-transitional.dtd">']


def random_page(chance):
    tags = chance.sample(TAGS, chance.choice([3, 6, 12, 40]))
    page = chance.choice(TYPES)
    for _ in range(chance.choice([3, 8, 20, 30])):
        way = chance.randrange(10)
        tag = chance.choice(tags)
        # Nothing works any more after this one.
        if tag == 'plaintext' and chance.randrange(4): tag = 'p'
        if way < 5: page += '<' + tag + ''.join(' ' + chance.choice(ATTRIBUTES) for _ in range(chance.choice([0, 0, 0, 1, 2]))) + chance.choice(['>', '>', '>', '>', '/>'])
        elif way < 8: page += f'</{tag}>'
        else: page += chance.choice(TEXTS)
    return page


SCRIPT = r'''<!doctype html><meta charset=utf-8><body><script>
function show(root) {
  let out = '';
  function go(n, depth) {
    const line = '| ' + '  '.repeat(depth);
    if (n.nodeType == 10) out += line + '<!DOCTYPE ' + n.name + (n.publicId || n.systemId ? ' "' + n.publicId + '" "' + n.systemId + '"' : '') + '>\n';
    else if (n.nodeType == 3) out += line + '"' + n.data + '"\n';
    else if (n.nodeType == 8) out += line + '<!-- ' + n.data + ' -->\n';
    else if (n.nodeType == 7) out += line + '<?' + n.target + ' ' + n.data + '?>\n';
    else {
      const space = n.namespaceURI.endsWith('svg') ? 'svg ' : n.namespaceURI.endsWith('MathML') ? 'math ' : '';
      out += line + '<' + space + n.localName + '>\n';
      for (const a of n.attributes) out += line + '  ' + a.name + '="' + a.value + '"\n';
      if (n.localName == 'template' && !space) { out += line + '  content\n'; for (const c of n.content.childNodes) go(c, depth + 2); }
      for (const c of n.childNodes) go(c, depth + 1);
    }
  }
  for (const c of root.childNodes) go(c, 0);
  return out;
}
const trees = PAGES.map(text => { const d = new DOMParser().parseFromString(text, 'text/html'); return (d.compatMode == 'BackCompat' ? 'quirks\n' : '') + show(d); });
document.body.textContent = '';
const all = document.createElement('pre');
all.textContent = 'hex' + Array.from(new TextEncoder().encode(JSON.stringify(trees)), b => b.toString(16).padStart(2, '0')).join('');
document.body.append(all);
</script>'''


def ask_chromium(pages):
    with tempfile.TemporaryDirectory() as folder:
        with open(folder + '/pages.html', 'w') as file: file.write(SCRIPT.replace('PAGES', json.dumps(pages).replace('<', r'\u003c')))
        out = subprocess.run(['chromium', '--headless', '--disable-gpu', f'--user-data-dir={folder}/user', '--virtual-time-budget=20000', '--dump-dom', f'file://{folder}/pages.html'],
                             capture_output=True, text=True, timeout=100).stdout
    return json.loads(bytes.fromhex(re.search('<pre>hex([0-9a-f]*)', out)[1]))


if __name__ == '__main__':
    chance = random.Random(int(sys.argv[2]))
    pages = [random_page(chance) for _ in range(int(sys.argv[3]))]
    theirs = ask_chromium(pages)
    ours = ask(sys.argv[1], [('', 1 << 20, page.encode()) for page in pages])
    agreed = [(page, tree) for page, tree, our in zip(pages, theirs, ours) if plain(tree) == plain(our)]
    for page, tree, our in zip(pages, theirs, ours):
        if plain(tree) != plain(our) and len(sys.argv) < 5: print(f'---- {page!r}\n-- Chromium\n{tree}-- we\n{our}')
    print(len(pages), 'pages,', len(pages) - len(agreed), 'different')
    if len(sys.argv) > 4:
        with open(sys.argv[4], 'w', newline='') as file:
            file.write('\n'.join(f'#data\n{page}\n#errors\n#document\n{tree}' for page, tree in agreed))
