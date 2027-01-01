"""Asks tests/layout/show.pwny where everything in a page is, and compares that with what Chromium said, which chromium.py wrote into random.txt and own.txt.
Usage: layout.py PROGRAM FILES..."""
import json, os, struct, subprocess, sys, threading

MEMORY = 1 << 26
# Chromium adds up the widths of letters with a little less than 64ths of a pixel, so that is no difference, and sideways, a long line can have a bit more.
NEAR = 0.4


def ask(program, cases, seed=1):
    """Sends cases of (page, width, height, memory, another width or 0). For each, gives back 0, or 1 if the memory was too small and 2 if the steps ran out, how
    much memory was used, and a list with the areas of each element and text: (left, top, width, height)."""
    child = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    def send():
        try:
            for page, width, height, memory, other in cases: child.stdin.write(struct.pack('<6Q', seed, memory, width, height, other, len(page)) + page)
            child.stdin.write(bytes(48))
            child.stdin.close()
        except BrokenPipeError: pass
    threading.Thread(target=send, daemon=True).start()
    for page, *_ in cases:
        head = child.stdout.read(24)
        if len(head) < 24:
            print(f'the program ended at {page[:3000]!r}', file=sys.stderr, flush=True)
            # The thread above may still wait to send something, and would never let Python end.
            os._exit(1)
        full, used, size = struct.unpack('<3Q', head)
        numbers, at, places = struct.unpack(f'<{size // 8}q', child.stdout.read(size)), 0, []
        while at < len(numbers):
            amount = numbers[at]
            places.append([tuple(n / 64 for n in numbers[at + 1 + 4 * i:at + 5 + 4 * i]) for i in range(amount)])
            at += 1 + 4 * amount
        yield full, used, places
    child.wait()


def differences(ours, theirs):
    """Where the places differ, as (number, element, ours, theirs). Areas without a width or a height can be anywhere."""
    def seen(areas):
        out = []
        for a in sorted((a for a in areas if a[2] > 0 and a[3] > 0), key=lambda a: (a[1], a[0])):
            # Chromium has parts of their own for tabs and hyphens.
            if out and out[-1][1] == a[1] and out[-1][3] == a[3] and abs(out[-1][0] + out[-1][2] - a[0]) < NEAR: out[-1] = (*out[-1][:2], a[0] + a[2] - out[-1][0], a[3])
            else: out.append(a)
        return out
    if len(ours) != len(theirs): return [(0, 'the page', len(ours), len(theirs))]
    wrong = []
    for i, (mine, (name, areas)) in enumerate(zip(ours, theirs)):
        if name in ('col', 'colgroup'): continue
        mine, areas = seen(mine), seen(areas)
        if len(mine) != len(areas) or any(abs(a - b) > NEAR + (i % 2 == 0) * min(1, abs(one[0] + one[2]) / 800) for one, other in zip(mine, areas) for i, (a, b) in enumerate(zip(one, other))): wrong.append((i, name, mine, areas))
    return wrong


if __name__ == '__main__':
    cases = [json.loads(line) for name in sys.argv[2:] for line in open(name)]
    wrong = 0
    # Every second page is laid out with another width first.
    asked = [(case['page'].encode(), case['width'], case['height'], MEMORY, i % 2 * 333) for i, case in enumerate(cases)]
    for case, (full, _, places) in zip(cases, ask(sys.argv[1], asked)):
        found = differences(places, case['places'])
        if found or full:
            wrong += 1
            if wrong < 20: print(case['page'], 'memory or steps ran out' if full else '', *found[:3], sep='\n    ')
    print(f'{len(cases)} pages, {wrong} wrong')
