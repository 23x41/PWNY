"""Lets tests/cookies/jar.pwny keep cookies. Usage: jar.py PROGRAM own | FILE...   The files were made by chromium.py."""
import json, subprocess, sys, time


def orders(program, lines):
    out = subprocess.run([program], input='\n'.join(lines).encode() + b'\n', stdout=subprocess.PIPE)
    if out.returncode: sys.exit(f'the program ended with {out.returncode}')
    return out.stdout.decode('utf-8', 'replace').split('\n')[:-1]


def ask(program, walks, now=None):
    """What a server hears at each page of a walk from page to page"""
    lines, before = [f'T {now or int(time.time())}'], ''
    for w in walks:
        lines += ['C']
        for i, (address, cookies) in enumerate(w):
            lines += [('G ' if not i or same(before, address) else 'L ') + address] + [f'S {address}|{c}' for c in cookies]
            before = address
    heard = iter(orders(program, lines))
    return [[next(heard) for _ in w] for w in walks]


def same(a, b):
    """Is it the same site, for the sites in the walks? Each has the number of its walk in its own name, apart from names that are an end themselves."""
    def site(address):
        scheme, _, host = address.split('/')[:3]
        parts = host.split('.')
        own = [i for i, p in enumerate(parts) if p[0] == 'w' and p[1:].isdigit()]
        return scheme, '.'.join(parts[own[0]:] if own else parts)
    return site(a) == site(b)


# An address, what the server says there, and then the addresses where somebody listens, with what has to come there. `L` and `P` are as in jar.pwny.
OWN = [
    (['https://a.com/ x=1'], ['G https://a.com/|x=1', 'G http://a.com/|x=1', 'G https://b.a.com/|', 'G https://a.com.b.com/|', 'L https://a.com/|x=1', 'P https://a.com/|']),
    (['https://a.com/ x=1; Domain=a.com'], ['G https://a.com/|x=1', 'G https://b.a.com/|x=1', 'G https://ba.com/|']),
    (['https://a.com/ x=1; SameSite=None; Secure'], ['P https://a.com/|x=1', 'G http://a.com/|']),
    (['https://a.com/ x=1; SameSite=None'], ['G https://a.com/|']),
    (['https://a.com/ x=1; SameSite=Strict'], ['L https://a.com/|', 'P https://a.com/|', 'G https://a.com/|x=1']),
    # Nobody gets one for all of an end, and numbers aren't names.
    (['https://a.co.uk/ x=1; Domain=co.uk', 'https://a.com/ x=1; Domain=com', 'https://a.github.io/ x=1; Domain=github.io'], ['G https://a.co.uk/|', 'G https://a.com/|', 'G https://a.github.io/|']),
    (['https://github.io/ x=1; Domain=github.io'], ['G https://github.io/|x=1', 'G https://a.github.io/|']),
    (['http://10.0.0.1/ x=1; Domain=0.0.1', 'http://10.0.0.1/ y=1; Domain=10.0.0.1'], ['G http://10.0.0.1/|y=1', 'G http://9.10.0.0.1/|']),
    # Without encryption, nobody puts something over a cookie that came with it.
    (['https://a.com/ x=good; Secure', 'http://a.com/ x=bad', 'http://b.a.com/ x=bad; Domain=a.com', 'http://a.com/ y=bad; Secure'], ['G https://a.com/|x=good', 'G http://a.com/|']),
    (['http://a.com/ x=1; Path=/', 'http://a.com/b/c y=2', 'http://a.com/b/c z=3; Path=/b/c'], ['G http://a.com/b/c?d|z=3; y=2; x=1', 'G http://a.com/b/|y=2; x=1', 'G http://a.com/bc|x=1']),
    # The same name again keeps its place.
    (['http://a.com/ x=1', 'http://a.com/ y=1', 'http://a.com/ x=2'], ['G http://a.com/|x=2; y=1']),
    (['http://a.com/ x=1; Max-Age=10', 'http://a.com/ y=1; Max-Age=20', 'http://a.com/ z=1; Expires=Fri, 15 Jan 2027 08:00:15 GMT'],
     ['T 1800000009', 'G http://a.com/|x=1; y=1; z=1', 'T 1800000010', 'G http://a.com/|y=1; z=1', 'T 1800000015', 'G http://a.com/|y=1', 'T 1800000020', 'G http://a.com/|']),
    # Nothing lives longer than 400 days.
    (['http://a.com/ x=1; Max-Age=999999999'], ['T 1834559999', 'G http://a.com/|x=1', 'T 1834560000', 'G http://a.com/|']),
    (['http://a.com/ x=1', 'http://b.a.com/ y=1', 'http://b.com/ z=1'], ['F b.a.com|2', 'G http://b.a.com/|', 'G http://b.com/|z=1']),
    ([f'http://a.com/ n{i}=1' for i in range(181)], ['G http://a.com/|' + '; '.join(f'n{i}=1' for i in range(1, 181)), 'F a.com|180']),
    # A full jar loses what nobody has asked for.
    (['http://a.com/ x=' + 'a' * 4000] + [f'http://b{i}.com/ y={"b" * 4000}' for i in range(40)], ['G http://a.com/|', 'G http://b39.com/|y=' + 'b' * 4000]),
]
# From https://github.com/publicsuffix/list/blob/main/tests/test_psl.txt, and others. Where the list has nothing, a site is the name itself.
SITES = '''com com|example.com example.com|b.example.com example.com|a.b.example.com example.com|biz biz|domain.biz domain.biz|b.domain.biz domain.biz|uk.com uk.com|example.uk.com example.uk.com
b.example.uk.com example.uk.com|mm mm|c.mm c.mm|b.c.mm b.c.mm|a.b.c.mm b.c.mm|jp jp|test.jp test.jp|www.test.jp test.jp|ac.jp ac.jp|test.ac.jp test.ac.jp|kyoto.jp kyoto.jp|test.kyoto.jp test.kyoto.jp
ide.kyoto.jp ide.kyoto.jp|b.ide.kyoto.jp b.ide.kyoto.jp|a.b.ide.kyoto.jp b.ide.kyoto.jp|c.kobe.jp c.kobe.jp|b.c.kobe.jp b.c.kobe.jp|a.b.c.kobe.jp b.c.kobe.jp|city.kobe.jp city.kobe.jp
www.city.kobe.jp city.kobe.jp|ck ck|test.ck test.ck|b.test.ck b.test.ck|a.b.test.ck b.test.ck|www.ck www.ck|www.www.ck www.ck|us us|test.us test.us|ak.us ak.us|test.ak.us test.ak.us
k12.ak.us k12.ak.us|www.test.k12.ak.us test.k12.ak.us|xn--fiqs8s xn--fiqs8s|www.xn--85x722f.xn--fiqs8s xn--85x722f.xn--fiqs8s|example.nowhere example.nowhere|a.example.nowhere example.nowhere
localhost localhost|10.0.2.2 10.0.2.2|a.github.io a.github.io|b.a.github.io a.github.io|zzz zzz|0 0|zw.zw zw.zw|a.zw.zw zw.zw'''.replace('\n', '|').split('|')


def own(program):
    lines, want = [], []
    for said, asked in OWN:
        lines += ['C', 'T 1800000000'] + ['S ' + s.replace(' ', '|', 1) for s in said]
        for a in asked:
            order, *answer = a.split('|', 1)
            lines.append(order)
            want += answer and [(order, answer[0])]
    for s in SITES: lines.append('E ' + s.split()[0]); want.append((lines[-1], s.split()[1]))
    wrong = [(w, got) for w, got in zip(want, orders(program, lines), strict=True) if w[1] != got]
    for w in wrong: print(w)
    print(len(want), 'answers,', len(wrong), 'wrong')


if __name__ == '__main__':
    if sys.argv[2] == 'own': own(sys.argv[1])
    for file in sys.argv[2:] if sys.argv[2] != 'own' else []:
        known = [json.loads(line) for line in open(file)]
        # The dates in there are far enough away from this one.
        wrong = [(w, mine, want) for (w, want), mine in zip(known, ask(sys.argv[1], [w for w, _ in known], 1798800000)) if mine != want]
        for one in wrong[:3]: print(one)
        print(len(known), 'walks,', len(wrong), 'wrong')
