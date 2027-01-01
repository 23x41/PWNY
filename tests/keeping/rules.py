"""Asks tests/keeping/rules.pwny about answers of web servers. Usage: rules.py PROGRAM [SEEDS]"""
import random, subprocess, sys

DATE = 'Fri, 15 Jan 2027 08:00:00 GMT'           # 1800000000, which is now
HOUR = 'Fri, 15 Jan 2027 09:00:00 GMT'
DAYS = 'Tue, 05 Jan 2027 08:00:00 GMT'           # 10 days earlier
YEAR = 31536000

# The header, and then: may it be kept, do we always have to ask, does it depend on cookies, and its life for a page, a part, and with 77 from before
LIFE = [
    ('', 'yes no no 0 0 77'),
    ('Cache-Control: max-age=60', 'yes no no 60 60 60'),
    ('cache-control:PUBLIC , Max-Age = 60', 'yes no no 60 60 60'),
    ('Cache-Control: public\nCache-Control: max-age=60', 'yes no no 60 60 60'),
    ('Cache-Control: max-age="60"', 'yes no no 60 60 60'),
    ('Cache-Control: max-age=60, max-age=5', 'yes no no 5 5 5'),
    ('Cache-Control: s-maxage=60', 'yes no no 0 0 77'),
    ('Cache-Control: max-age=6x', 'yes no no 0 0 0'),
    ('Cache-Control: max-age=-1', 'yes no no 0 0 0'),
    ('Cache-Control: max-age', 'yes no no 0 0 0'),
    ('Cache-Control: max-age=99999999999999999999999', f'yes no no {YEAR} {YEAR} {YEAR}'),
    ('Cache-Control: no-store', 'no no no 0 0 77'),
    ('Cache-Control: max-age=60\nCache-Control: no-store', 'no no no 60 60 60'),
    ('Cache-Control: no-cache, max-age=60', 'yes yes no 0 0 0'),
    ('Cache-Control: no-cache="set-cookie, x", max-age=60', 'yes yes no 0 0 0'),
    # Words between quotation marks say nothing.
    ('Cache-Control: private="a, no-store, b", max-age=60', 'yes no no 60 60 60'),
    ('Cache-Control: x-no-store, no-storey', 'yes no no 0 0 77'),
    ('Cache-Control: ' + 'x' * 600, 'no no no 0 0 77'),
    ('Cache-Control: ' + 'x' * 300 + '\nCache-Control: ' + 'y' * 300, 'no no no 0 0 77'),
    (f'Date: {DATE}\nExpires: {HOUR}', 'yes no no 3600 3600 3600'),
    (f'Expires: {HOUR}', 'yes no no 3600 3600 3600'),
    (f'Date: {HOUR}\nExpires: {HOUR}', 'yes no no 0 0 0'),
    (f'Expires: {HOUR}\nCache-Control: max-age=5', 'yes no no 5 5 5'),
    ('Expires: 0', 'yes no no 0 0 0'),
    ('Expires:', 'yes no no 0 0 0'),
    (f'Expires: {DAYS}', 'yes no no 0 0 0'),
    # A guess: a tenth of the time since it changed, and a day at most
    (f'Date: {DATE}\nLast-Modified: {DAYS}', 'yes no no 0 86400 86400'),
    (f'Date: {HOUR}\nLast-Modified: {DATE}', 'yes no no 0 360 360'),
    (f'Date: {DATE}\nLast-Modified: {HOUR}', 'yes no no 0 0 0'),
    ('Last-Modified: yesterday', 'yes no no 0 0 0'),
    ('Vary: Accept-Encoding, User-Agent', 'yes no no 0 0 77'),
    ('Vary: Accept-Encoding,COOKIE', 'yes no yes 0 0 77'),
    ('Vary: Cookies', 'yes no no 0 0 77'),
    ('Vary: *', 'no no no 0 0 77'),
    ('Vary: Accept\nVary: x, *', 'no no no 0 0 77'),
    ('Vary: ' + 'x' * 600, 'no no no 0 0 77'),
]
# The same with the age that somebody else says, which is the last number
AGE = [
    ('Age: 12', '0 0 77 12'), ('Age: x', '0 0 77 0'), ('Age: 12\nCache-Control: max-age=60', '60 60 60 12'),
    (f'Date: {DATE}\nLast-Modified: Wed, 15 Jan 2020 08:00:00 GMT', '0 86400 86400 0'), (f'Date: {DATE}\nAge: 100000\nLast-Modified: Wed, 15 Jan 2020 08:00:00 GMT', '0 186400 186400 100000'),
    (f'Date: {DATE}\nAge: 100000\nLast-Modified: {DAYS}', '0 86400 86400 100000'),
]
# Headers, the address, whether it's for saving, and its name
NAMES = [
    ('', '/a/b.zip?c/d', 'no', 'b.zip'), ('', '/', 'no', 'index'), ('Content-Type: text/html', '/', 'no', 'index.html'), ('Content-Type: text/html', '/wiki/Cat', 'no', 'Cat.html'),
    ('Content-Type: text/html', '/a.HTM', 'no', 'a.HTM'), ('Content-Type: text/html', '/v1.5', 'no', 'v1.5.html'), ('', '/a%20b%2Fc.txt', 'no', 'c.txt'), ('', '/a%20b', 'no', 'a b'), ('', '/%2e%2e', 'no', 'index'),
    ('', '/a%00%0a%22b', 'no', 'a---b'), ('Content-Disposition: attachment', '/x.zip', 'yes', 'x.zip'), ('Content-Disposition: ATTACHMENT; FileName=a.txt', '/x', 'yes', 'a.txt'),
    ('Content-Disposition: inline; filename=a.txt', '/x', 'no', 'a.txt'), ('Content-Disposition: attachments', '/x', 'no', 'x'),
    ('Content-Disposition: attachment; filename="a;b \\"c\\".txt"', '/x', 'yes', 'a;b -c-.txt'), ('Content-Disposition: attachment; filename="../../etc/passwd"', '/x', 'yes', 'passwd'),
    ('Content-Disposition: attachment; filename="C:\\\\x\\\\y.txt"', '/x', 'yes', 'y.txt'), ('Content-Disposition: attachment; filename=".."', '/x', 'yes', 'x'), ('Content-Disposition: attachment; filename=""', '/x', 'yes', 'x'),
    ('Content-Disposition: attachment; filename=".profile"', '/x', 'yes', 'profile'), ('Content-Disposition: attachment; filename="a; filename=b"', '/x', 'yes', 'a; filename=b'),
    ("Content-Disposition: attachment; filename=\"bad.txt\"; filename*=UTF-8''sch%C3%B6n%20a.txt", '/x', 'yes', 'schön a.txt'), ("Content-Disposition: attachment; filename*=nothing; filename=b.txt", '/x', 'yes', 'b.txt'),
    ("Content-Disposition: attachment; filename*=UTF-8''..%2F..%2Fa.txt", '/x', 'yes', 'a.txt'),
    ('Content-Disposition: attachment; filename="' + 'a' * 100 + '.tar.gz"', '/x', 'yes', 'a' * 49 + '.gz'), ('', '/' + '%C3%B6' * 40, 'no', 'ö' * 26), ('', '/x' + '%C3%B6' * 40, 'no', 'x' + 'ö' * 25),
    ('Content-Type: text/html', '/' + 'a' * 80, 'no', 'a' * 47 + '.html'), ('', '/a.' + 'b' * 80, 'no', 'a.' + 'b' * 50),
]


def numbered(name):
    at = name.rfind('.')
    return name + '-999' if at < 1 or len(name[at:].encode()) > 12 else name[:at] + '-999' + name[at:]


def ask(program, cases):
    text = ''.join(f'A http://a.com{path}\nHTTP/1.1 200 OK\n{head}{chr(10) if head else ""}\n' for head, path in cases)
    out = subprocess.run([program], input=text.encode(), stdout=subprocess.PIPE)
    if out.returncode: sys.exit(f'the program ended with {out.returncode}')
    return out.stdout.split(b'\n')[:-1]


cases = [(h, '/x') for h, _ in LIFE] + [(h, '/x') for h, _ in AGE] + [(h, p) for h, p, *_ in NAMES]
want = [f'{w} 0 no x|x-999' for _, w in LIFE] + [f'yes no no {w} no x|x-999' for _, w in AGE] + [f'yes no no 0 0 77 0 {s} {n}|{numbered(n)}' for *_, s, n in NAMES]
got = [line.decode() for line in ask(sys.argv[1], cases)]
wrong = [(c[0][:80], c[1][:40], w, g) for c, w, g in zip(cases, want, got, strict=True) if w != g]

# Nonsense of all kinds. Whatever a server says, the name has to be one that a folder can have, also with a number.
luck = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
PARTS = ['attachment', ';', ' ', 'filename', '*', '=', '"', "'", "UTF-8''", '%', '%2F', '/', '\\', '.', '..', 'a', 'ö', 'x' * 30, '.html', '%00', ',', 'max-age', 'no-cache', '9' * 20, '\t', 'b.c']
some = lambda most: ''.join(luck.choices(PARTS, k=luck.randrange(most)))
odd = [(f'Content-Disposition: {some(20)}\nCache-Control: {some(20)}\nContent-Type: {luck.choice(["text/html", "image/png"])}\nVary: {some(5)}', '/' + some(12).replace('%00', 'z')) for _ in range(5000)]
for case, line in zip(odd, ask(sys.argv[1], odd), strict=True):
    for name in line.split(b' ', 8)[8].split(b'|'):
        if not 0 < len(name) < 60 or name in (b'.', b'..') or b'/' in name or min(name) < 32 or 127 in name: wrong.append((case, name))
for w in wrong[:20]: print(w)
print(len(cases) + len(odd), 'answers,', len(wrong), 'wrong')
