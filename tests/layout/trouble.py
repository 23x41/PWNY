"""Pages that want to do harm: damaged ones, too little memory, and too much of everything. Usage: trouble.py PROGRAM [SEED]"""
import os, random, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from layout import MEMORY, ask
from pages import random_page

seed = int(sys.argv[2]) if len(sys.argv) > 2 else 1
chance = random.Random(seed)
usual = [(page.encode(), width, height) for page, width, height in (random_page(chance) for _ in range(700))]

# ---- Damaged ----
SIGNS = [b'<div>', b'</div>', b'<table>', b'<td>', b'<tr>', b'</table>', b'<span>', b'</span>', b'<li>', b'<p>', b'<br>', b'<caption>', b'<col span=9>', b'<button>', b'<fieldset><legend>', b'<details>', b'<select><option>', b'<svg viewBox="0 0 1 9">', b'&shy;',
         b'\0', b'\xff', b'\xf0\x9f', b'\xe4\xb8\xad', b'\t', b'\n', b' colspan=999999999999 ', b' rowspan=0 ', b' rowspan=70000 ', b' width=99999999999 ']
VALUES = [b'0', b'-1px', b'1e9px', b'-1e9px', b'99999999999999999999px', b'100%', b'-500%', b'1e7%', b'0.001px', b'auto', b'min-content', b'stretch', b'calc(100% - 9px)', b'1e6']
NAMES = b'width height min-width max-width min-height max-height margin margin-left margin-top padding border-width font-size line-height letter-spacing text-indent top left right bottom flex flex-basis flex-grow order gap vertical-align border-spacing tab-size'.split()
WORDS = [b'display:flex', b'display:inline-flex', b'display:table', b'display:table-cell', b'display:table-row', b'display:inline', b'display:inline-block', b'display:block', b'display:list-item', b'display:contents', b'display:none', b'display:table-caption',
         b'display:table-column', b'float:left', b'float:right', b'clear:both', b'position:absolute', b'position:fixed', b'position:relative', b'flex-wrap:wrap', b'flex-direction:column', b'white-space:pre-wrap', b'border-collapse:collapse', b'table-layout:fixed',
         b'word-break:break-all', b'overflow:hidden', b'border-style:solid', b'box-sizing:border-box', b'list-style-position:inside', b'vertical-align:top', b'align-items:baseline']


def any_style(): return b';'.join(chance.choice(WORDS) if chance.random() < .6 else chance.choice(NAMES) + b':' + chance.choice(VALUES) for _ in range(chance.randrange(1, 5)))


def damage(text):
    text = bytearray(text)
    for _ in range(chance.choice([1, 2, 4, 20])):
        at = chance.randrange(len(text) + 1)
        way = chance.randrange(5)
        if way == 0: text[at:at] = chance.choice(SIGNS)
        elif way == 1: del text[at:at + chance.randrange(1, 12)]
        elif way == 2: text[at:at] = b'<div style="' + any_style() + b'">'
        elif way == 3: text[at:at] = b';' + any_style() + b';'
        else: text[at:at] = text[(k := chance.randrange(len(text) + 1)):k + chance.randrange(60)]
    return bytes(text)


damaged = [(damage(page), width, height, MEMORY, chance.choice([0, 0, 1, 77, 5000])) for page, width, height in usual for _ in range(2)]
# Any element in any other one, with any style
TAGS = b'div span p table tr td tbody caption col li ul button fieldset legend details summary b input img textarea select svg br'.split()
for _ in range(1500):
    text = b''.join(chance.choice([b'a', b' ', b'word ', b'</%s>' % chance.choice(TAGS)]) if chance.random() < .4 else b'<%s style="%s">' % (chance.choice(TAGS), any_style()) for _ in range(chance.randrange(40)))
    damaged.append((b'<!doctype html>' * chance.randrange(2) + text, chance.choice([0, 1, 300, 800, 100000]), chance.choice([0, 600]), MEMORY, chance.choice([0, 0, 500])))

# ---- Memory that ends anywhere ----
LEAST = 65536
few = []
for _ in range(500):
    some = [chance.choice(usual) for _ in range(chance.choice([2, 10, 30]))]
    few.append((b''.join(page for page, *_ in some), 800, 600, LEAST + chance.randrange(chance.choice([10000, 200000])) // 8 * 8, chance.choice([0, 400])))

# ---- Much of the same ----
N = 20000
DEEP = 400
def styled(style, text=b''): return b'<div style="' + style + b'">' + text
def sheet(style, tag=b'div'): return b'<!doctype html><style>' + tag + b'{' + style + b'}</style>'
many_floats = b''.join(b'<i style="float:%s;width:%dpx;height:%dpx"></i>' % (chance.choice([b'left', b'right']), chance.randrange(300), chance.randrange(50)) for _ in range(N // 4))
large = {
    'deep blocks': b'<div>' * DEEP + b'a', 'deep flex': sheet(b'display:flex') + b'<div>' * DEEP + b'a', 'deep columns': sheet(b'display:flex;flex-direction:column;flex:1') + b'<div>a' * DEEP,
    'deep flex with parts': sheet(b'display:flex;height:50%;min-height:1%;flex:1 1 50%') + b'<div>a' * DEEP, 'deep wrap': sheet(b'display:flex;flex-wrap:wrap;align-items:center') + b'<div>a<b>b</b>' * DEEP,
    'deep tables': b'<table><tr><td>a<td>' * (DEEP // 4), 'deep tables with heights': b'<table height=100%><tr height=50%><td rowspan=2 height=50%>a<td height=50%>' * (DEEP // 4), 'deep floats': sheet(b'float:left') + b'<div>a' * DEEP,
    'deep atoms': sheet(b'display:inline-block') + b'<div>a b' * DEEP, 'deep inline': b'<b>' * DEEP + b'a b c d' * 50, 'deep away': sheet(b'position:absolute;left:1px') + b'<div>a' * DEEP,
    'deep everything': b''.join(styled(any_style().replace(b'display:none', b'display:flex')) for _ in range(DEEP)) + b'a', 'deep mix': (styled(b'display:flex') + b'<table><tr><td>' + styled(b'float:left') + styled(b'display:inline-block')) * (DEEP // 5) + b'a b',
    'blocks': b'<p>a' * N, 'empty blocks': b'<div></div>' * N, 'empty in empty': (b'<div>' * 20 + b'</div>' * 20) * (N // 20), 'lines': b'<br>' * N, 'words': b'word ' * (N * 5), 'one word': b'w' * (N * 10), 'spaces': b' ' * (N * 10), 'kept spaces': b'<pre>' + b' ' * (N * 5),
    'hyphens': b'a&shy;' * N, 'places to break': b'<wbr>' * N, 'narrow': styled(b'width:1px;word-break:break-all', b'ab ' * N), 'inline': b'<b>a</b>' * N, 'open inline': b'<b style="padding:1px">' * 300 + b'a ' * N, 'atoms': b'<canvas width=9 height=9></canvas>' * N,
    'floats': b'<!doctype html>' + many_floats, 'floats in lines': b'<!doctype html>a ' + many_floats.replace(b'</i>', b'</i>a '), 'wide floats': sheet(b'float:left;width:60%;height:5px') + b'<div></div>' * (N // 4), 'blocks beside floats': many_floats + styled(b'overflow:hidden;width:300px', b'a</div>') * 2000,
    'items': sheet(b'display:flex', b'body') + b'<p>a</p>' * N, 'ordered items': sheet(b'display:flex', b'body') + b''.join(b'<p style="order:%d">a</p>' % (N - i) for i in range(N)), 'wrapped items': sheet(b'display:flex;flex-wrap:wrap', b'body') + b'<p style="width:30%;flex:1">a</p>' * N,
    'items with limits': sheet(b'display:flex', b'body') + b''.join(b'<p style="flex:1;max-width:%dpx">a</p>' % i for i in range(N // 4)), 'rows': b'<table>' + b'<tr><td>a<td>b' * (N // 2), 'columns': b'<table><tr>' + b'<td>a' * N, 'many cells': b'<table>' + (b'<tr>' + b'<td>a' * 100) * 300,
    'wide cells': b'<table>' + b''.join(b'<tr><td colspan=%d>a' % i for i in range(1000)), 'wide cells everywhere': b'<table>' + b''.join(b'<tr><td colspan=%d>a' % chance.randrange(1, 1000) for _ in range(5000)),
    'high cells': b'<table>' + b'<tr><td rowspan=65534>a<br>b' * 900, 'higher and higher': b'<table>' + b''.join(b'<tr><td rowspan=%d>a<br>b<td>c' % (i % 700 + 1) for i in range(3000)), 'high and wide': b'<table>' + b'<tr><td rowspan=65534 colspan=1000>a' * 2000,
    'shared borders': b'<table border=1 style="border-collapse:collapse">' + b'<tr><td colspan=1000 rowspan=1000>a' * 1500, 'table columns': b'<table>' + b'<col span=1000>' * 1000 + b'<tr><td>a', 'captions': b'<table>' + b'<caption>a</caption>' * N, 'tables': b'<table><tr><td>a</table>' * (N // 4),
    'lists': b'<ol><li>a' * 300, 'items of a list': b'<ol start=-5 style="list-style-type:lower-roman">' + b'<li>a' * N, 'large numbers': b'<ol start=2147483000 style="list-style-type:lower-alpha">' + b'<li>a' * 1000, 'away': b'<i style="position:absolute">a</i>' * N, 'titles': b'<fieldset><legend>a</legend>' * 300,
    'options': b'<select>' + b'<option>word' * N, 'huge': styled(b'width:1e30px;height:1e30px;margin:1e30px;padding:1e30px', styled(b'width:1000000%;height:1000000%', b'a')), 'huge letters': styled(b'font-size:1e9px;line-height:1e9', b'a b'), 'pictures': b'<img width=99999999 height=99999999 style="width:50%">' * 100,
    'negative': sheet(b'margin:-9999999px') + b'<div>a' * DEEP, 'percents': b'<table width=100%><tr>' + b'<td width=100%>a' * 500,
}
harmful = [(page, 800, 600, 1 << 28, 0) for page in large.values()]

if __name__ == '__main__':
    started = time.time()
    answers = list(ask(sys.argv[1], damaged, seed))
    assert not any(full for full, _, _ in answers), 'there was enough memory, and there were enough steps'
    # Laying a page out again with the width that it had before gives the same again.
    again = list(ask(sys.argv[1], [(*case[:4], 0) for case in damaged[:800]], seed + 77))
    wrong = [case for case, (_, _, a), (_, _, b) in zip(damaged, again, answers) if a != b]
    assert not wrong, f'{len(wrong)} pages look different after another width: {min(wrong, key=lambda case: len(case[0]))}'
    ended = sum(full == 1 for full, _, _ in ask(sys.argv[1], few, seed))
    assert 100 < ended < 450, f'{ended} pages needed more memory'
    tired = []
    for name, (full, used, _) in zip(large, ask(sys.argv[1], harmful, seed)):
        now = time.time()
        if os.environ.get('SHOW'): print(name, full, used, round(now - started, 2))
        started = now
        assert full != 1, f'{name} needs more memory'
        if full: tired.append(name)
    print(len(damaged) + 800 + len(few) + len(harmful), 'pages,', ended, 'needed more memory, and the steps ran out on', len(tired), *tired[:9])
