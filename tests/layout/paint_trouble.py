"""Draws the pages of trouble.py, scrolled anywhere and with little memory. Usage: paint_trouble.py PROGRAM [SEED]"""
import os, random, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint import MEMORY, paint
from trouble import damaged, few, harmful, usual

chance = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
EMPTY = b'\x55' * 4                               # what was in the picture before


def view(): return chance.choice([1, 77, 320]), chance.choice([1, 50, 240]), chance.choice([0, 0, 0, 5, 300, 10 ** 7]), chance.choice([0, 0, 5, 300, 10 ** 7]), chance.randrange(4)


drawn = [(page, *view()) for page, *_ in damaged[::2]] + [(page, *view(), memory) for page, _, _, memory, _ in few[::2]] + [(page, 320, 240, 0, 300 * (i % 2), 0, 1 << 28) for i, (page, *_) in enumerate(harmful)]
ended = tired = 0
for case, (full, _, _, dots) in zip(drawn, paint(sys.argv[1], drawn)):
    ended += full == 1
    tired += full == 2
    assert full or all(dots[i:i + 4] != EMPTY for i in range(0, len(dots), 4)), f'a part of the picture is missing: {case}'

# What is on the page looks the same wherever it is in the window.
still = [page for page, *_ in usual if not any(word in page for word in (b'fixed', b'sticky'))][:300]
for page, (_, _, high, a), (_, _, _, b) in zip(still, paint(sys.argv[1], [(page, 300, 200, 0, 0, 0) for page in still]), paint(sys.argv[1], [(page, 300, 200, 0, 61, 0) for page in still])):
    assert a[61 * 1200:] == b[:-61 * 1200], f'it looks different further up: {page}'
print(len(drawn) + 2 * len(still), 'pages,', ended, 'needed more memory, and for', tired, 'there was too much to draw')
