"""Pages and sheets that want to do harm: damaged ones, too little memory, and too much of everything. Usage: trouble.py PROGRAM [SEED]"""
import json, os, random, sys, time

sys.path.insert(0, os.path.dirname(__file__))
from styles import MEMORY, PROPERTIES, ask
from pages import random_page

seed = int(sys.argv[2]) if len(sys.argv) > 2 else 1
chance = random.Random(seed)
usual = [(page.encode(), sheet.encode(), width, height) for page, sheet, width, height in (random_page(chance) for _ in range(1500))]

# ---- Damaged ----
SIGNS = [b'{', b'}', b'(', b')', b'[', b']', b';', b':', b'"', b"'", b'\\', b'/*', b'*/', b'<!--', b'@', b'@media', b'@layer a', b'@property --x{syntax:"*";inherits:false;initial-value:', b'!', b',', b'>', b'&', b'#', b'.', b'%', b'var(', b'calc(', b'url(', b'\0', b'\xff', b'\xf0\x9f',
         b'999999999999999999999', b'-', b'e9', b'\n']


def damage(text):
    text = bytearray(text)
    for _ in range(chance.choice([1, 2, 4, 20])):
        at = chance.randrange(len(text) + 1)
        way = chance.randrange(4)
        if way == 0: text[at:at] = chance.choice(SIGNS)
        elif way == 1: del text[at:at + chance.randrange(1, 12)]
        elif way == 2: text[at:at + 1] = chance.choice(SIGNS)
        else: text[at:at] = text[(k := chance.randrange(len(text) + 1)):k + chance.randrange(60)]
    return bytes(text[:chance.randrange(len(text) + 1)] if chance.randrange(4) == 0 else text)


damaged = [(damage(page), damage(sheet), width, height, MEMORY) for page, sheet, width, height in usual for _ in range(2)]
for _ in range(1500):
    text = b''.join(chance.choice(SIGNS + [b'a', b'b', b'color', b'red', b'--x', b' ', b' ', b'1px', b'2']) for _ in range(chance.randrange(80)))
    damaged.append((b'<style>' + text + b'</style><a b><b style="' + text.replace(b'"', b'') + b'">', text, 600, 400, MEMORY))

# ---- Memory that ends anywhere ----
LEAST = 327680
few = []
for _ in range(700):
    some = [chance.choice(usual) for _ in range(chance.choice([2, 10, 30]))]
    few.append((b''.join(page for page, *_ in some), b''.join(sheet for _, sheet, *_ in some), 800, 600, LEAST + chance.randrange(chance.choice([20000, 600000])) // 8 * 8))

# ---- Much of the same ----
N = 60000
body = b'<div class=x><p id=i>a<b>b</b></div>'
deep = b'<div class=x>' * 400 + b'<b>'
wide = b'<p class=x></p>' * 3000
sheets = {
    'brackets': b'a{color:' + b'(' * N, 'squares': b'[' * N, 'blocks': b'a{' * N, 'sign blocks': b'&{' * N, 'not': b':not(' * N + b'a', 'is': b':is(a,' * N, 'has': b':has(' * N, 'calc': b'b{width:' + b'calc(1px + ' * N,
    'min': b'b{width:min(' + b'1px,' * N + b'2px)}', 'signs': b'b{width:calc(' + b'1px - ' * N + b'1px)}', 'negative': b'b{width:calc(' + b'-(' * N + b'1px', 'media': b'@media all{' * N, 'not media': b'@media ' + b'not (' * N,
    'and': b'@media all' + b' and (color)' * N + b'{b{color:red}}', 'supports': b'@supports ' + b'(' * N + b'color:red', 'layers': b''.join(b'@layer a%d{b{color:red}}' % i for i in range(N // 20)),
    'layer names': b'@layer ' + b'a.' * N + b'b;', 'unnamed layers': b'@layer{b{order:1}}' * (N // 10), 'layer list': b'@layer ' + b','.join(b'l%d' % i for i in range(N // 6)) + b';', 'deep layers': b'@layer a{' * N,
    'imports': b''.join(b'@import "a%d.css";' % i for i in range(3000)), 'import itself': b'@import "a.css";@import "b.css";b{color:red}', 'comments': b'/*' * N, 'escapes': b'\\' * N, 'text': b'"' + b'a\\\n' * N,
    'selector list': b'a,' * N + b'b{color:red}', 'compounds': b'div ' * N + b'{color:red}', 'children': b'*>' * N + b'*{color:red}', 'classes': b'.x' * N + b'{color:red}', 'many rules': b'b{color:red}' * (N // 4),
    'many own': b'b{' + b''.join(b'--a%d:1;' % i for i in range(N // 8)) + b'}', 'properties': b'b{' + b'color:red;' * N + b'}', 'nesting': (b'&,' * 20 + b'b{') * 400, 'parents': b'b,b,b,b{' * 60 + b'color:red',
    'url': b'b{background:url(' + b'a' * N, 'important': b'b{color:red' + b'!important' * N + b'}', 'number': b'b{width:' + b'9' * N + b'px}', 'small number': b'b{width:0.' + b'0' * N + b'1px;height:1e-' + b'9' * N + b'px}',
    # Each variable has the one before it ten times.
    'bomb': b':root{--a0:aaaaaaaaaa;' + b''.join(b'--a%d:' % i + b'var(--a%d)' % (i - 1) * 10 + b';' for i in range(1, 60)) + b'}b{color:var(--a59)}',
    'chain': b':root{--a0:red;' + b''.join(b'--a%d:var(--a%d);' % (i, i - 1) for i in range(1, 3000)) + b'}b{color:var(--a2999)}', 'loop': b':root{--a:var(--b);--b:var(--c,var(--a));--c:var(--a)}b{color:var(--a)}',
    'nested vars': b'b{color:' + b'var(--a,' * N + b'red', 'broken vars': b'b{color:var(' * N,
    # These look at very much for each element.
    'slow has': b':has(:has(b)) *{color:red} :has(* * * *) b{color:red}', 'slow children': b'* * * * * * * * * c{color:red} .x .x .x .x .x .x .y *{color:red}', 'slow brothers': b'* ~ * ~ * ~ * ~ c{color:red} .x ~ .x ~ .x ~ .y ~ *{color:red}',
    'slow place': b':nth-last-child(2n+1 of .x){color:red} :nth-child(3n of :not(.y)){order:2}', 'slow words': b''.join(b'[class*=y%d]{color:red}' % i for i in range(3000)),
    'registrations': b''.join(b'@property --a%d{syntax:"*";inherits:false;initial-value:%d}' % (i, i) for i in range(N // 20)) + b'@property --b{' * 3000, 'same class': b'.x{color:red}' * 20000,
}
harmful = [(name, place, page) for name in sheets for place, page in (('usual', body), ('deep', deep), ('wide', wide))]
# In the page itself, in another sheet, and in an attribute
large = [((b'<!doctype html><link rel=stylesheet href=a>' if i % 2 else b'<!doctype html><style>' + sheets[name] + b'</style>') + page, sheets[name], 800, 600, 1 << 26) for i, (name, _, page) in enumerate(harmful)]
large += [(b'<!doctype html><b style="' + text.replace(b'"', b"'") + b'">', b'', 800, 600, 1 << 26) for text in sheets.values()]
large += [(b'<!doctype html><link rel=stylesheet href=a><p class="' + b' '.join(b'c%d' % i for i in range(30000)) + b'">', b'.c29999{color:red}.c7{order:3}', 800, 600, 1 << 26),
          (b'<table>' * 3000 + b'<td>', b'', 800, 600, 1 << 26), (b'<link rel=stylesheet href=a>' * 5000 + b'<b>', b'b{color:red}', 800, 600, 1 << 26),
          (b'<table border=1 bordercolor=red>' + b'<tr><td>' * 3000, b'', 800, 600, 1 << 26)]

started = time.time()
answers = list(ask(sys.argv[1], damaged, seed))
assert not any(full for full, _, _ in answers), 'there was enough memory'
# The names are spread by chance, but the styles don't depend on it.
again = list(ask(sys.argv[1], damaged[:800], seed + 77))
assert [styles for _, _, styles in again] == [styles for _, _, styles in answers[:800]], 'another seed gives other styles'
ended = sum(full for full, _, _ in ask(sys.argv[1], few, seed))
assert 200 < ended < 600, f'{ended} pages needed more memory'
slowest, before = (0, ''), time.time()
for i, (full, used, styles) in enumerate(ask(sys.argv[1], large, seed)):
    now = time.time()
    slowest, before = max(slowest, (now - before, str(harmful[i][:2]) if i < len(harmful) else str(large[i][0][:60]))), now
if slowest[0] > 20: sys.exit(f'too slow: {slowest}')
if os.environ.get('SHOW_SLOWEST'): print(slowest, round(time.time() - started, 1), 'seconds in all')
print(len(damaged) + len(few) + len(large), 'pages,', ended, 'too long for their memory')
