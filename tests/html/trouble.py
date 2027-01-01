"""Pages that want to do harm: random and damaged ones, too little memory, and too much of everything. tree.pwny itself looks whether the tree makes sense.
Also all characters with names, compared with Python's. Usage: trouble.py PROGRAM [SEED]"""
import glob, os, random, sys
from html.entities import html5

sys.path.insert(0, os.path.dirname(__file__))
from trees import ask, read_tests

chance = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
pages = [page.encode('utf-8', 'surrogatepass') for path in sorted(glob.glob(os.path.dirname(__file__) + '/shared/*.dat')) for page, _, _ in read_tests(path)]
assert len(pages) > 1900
contexts = ['', '', '', 'td', 'tr', 'table', 'select', 'template', 'svg path', 'math mi', 'script', 'title', 'frameset', 'html', 'colgroup', 'foo']
cases = []

# Parts of several pages, damaged
for i in range(6000):
    page = bytearray(b''.join(chance.choice(pages) for _ in range(chance.choice([1, 2, 5]))))
    for _ in range(chance.randrange(6)):
        at = chance.randrange(len(page) + 1)
        way = chance.randrange(4)
        if way == 0: page[at:at] = chance.randbytes(chance.randrange(1, 4))
        elif way == 1: del page[at:at + chance.randrange(1, 9)]
        elif way == 2: page[at:at + 1] = chance.choice([b'<', b'>', b'&', b'\0', b'"', b"'", b'/', b'-', b'!', b'\r', b'=']) 
        else: del page[at:]
    cases.append((chance.choice(contexts), 1 << 20, bytes(page)))
for i in range(1000): cases.append((chance.choice(contexts), 65536, bytes(chance.choice(b'<>/!-&;#xap \0"\'=\r\n?[]\xff') for _ in range(chance.randrange(300)))))

# Memory that ends anywhere. What is there by then has to make sense.
start = 20000
rich = b''.join(pages)
few = [(chance.choice(contexts), start + chance.randrange(30000), rich[(at := chance.randrange(len(rich))):at + 20000]) for _ in range(1500)]

# Much of the same, in 200 KB each
many = [b'<div>', b'<b>', b'<b><p>', b'<a><div>', b'<b id=%d>', b'<b id=%d><p>', b'<font size=%d></p>', b'<table>', b'<table><td>', b'<table>x', b'<template>', b'<svg>', b'<svg><foreignObject>',
        b'<i></b><p>', b'<a href=%d><table>', b'<select><option>', b'<li>', b'<ul><li>', b'</p>', b'</br>', b'<body a%d=1>', b'<html a%d>', b'<p a%d a%d', b' a%d=x', b'<!--', b'<!-', b'<?a', b'<![CDATA[',
        b'&', b'&a', b'&#', b'&#99999999999999', b'&notit;', b'x<', b'<title>', b'<script><!--<script>', b'</script>', b'<frameset>', b'<button>', b'<nobr>', b'<applet>', b'</form><form>', b'<dd><dt>',
        b'<b><i><u><a><div></a></u></i></b>', b'<table><b>x<tr>', b'x<table>y</table>', b'\0', b'\r\n', b'<h1>', b'<math><mi>', b'<ruby><rt>', b'<table><caption><b>', b'<object><b>', b'<x%d>', b'</x%d>']
large = []
for part in many:
    page = b''.join(part.replace(b'%d', b'%d' % i) for i in range(200000 // len(part)))
    large.append((chance.choice(['', '', 'div']), 1 << 22, page))
    large.append(('', 1 << 22, b'<!doctype html><svg>' + page))
    large.append(('', 1 << 22, b'<table><tr><td a="' + page))

trees = ask(sys.argv[1], cases + few + large)
ended = sum(tree.removeprefix('quirks\n').startswith('full\n') for tree in trees[len(cases):len(cases) + len(few)])
assert ended > 300, f'only {ended} pages were too long'
assert not any(tree.removeprefix('quirks\n').startswith('full\n') for tree in trees[:len(cases)]), 'there was enough memory'

# Every name, as text and in an attribute, where those without a semicolon only count if no letter follows
names = list(html5)
page = ''.join(f'<p a="&{n}" b="&{n}x">&{n}</p>' for n in names)
lines = ask(sys.argv[1], [('div', 1 << 24, page.encode())])[0]
want = ''.join(f'| <p>\n|   a="{html5[n]}"\n|   b="{html5[n] + "x" if n.endswith(";") else "&" + n + "x"}"\n|   "{html5[n]}"\n' for n in names)
assert lines == want, next((a, b) for a, b in zip(lines.split('\n'), want.split('\n')) if a != b)
print(len(trees), 'pages,', ended, 'too long for their memory, and', len(names), 'names')
