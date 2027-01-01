"""Lets tests/forms/form.pwny fill in forms. Usage: forms.py PROGRAM own | FILE... | trouble SEED   The files were made by chromium.py."""
import json, random, struct, subprocess, sys

MEMORY = 1 << 26


def ask(program, cases):
    """For each (page, orders) and maybe the amount of memory, what comes to a server: method, address, kind and what is sent along."""
    head = b''.join(struct.pack('<3Q', len(p), len(o), *(more or [MEMORY])) + p + o for p, o, *more in cases)
    out = subprocess.run([program], input=head + bytes(24), stdout=subprocess.PIPE)
    at, found = 0, []
    while at < len(out.stdout):
        parts = []
        for _ in range(4):
            size, at = struct.unpack_from('<Q', out.stdout, at)[0], at + 8
            parts.append(out.stdout[at:at + size])
            at += size
        found.append(parts)
    if out.returncode or len(found) != len(cases): sys.exit(f'the program ended with {out.returncode} at {cases[min(len(found), len(cases) - 1)]!r}'[:3000])
    return found


ONE = '<form action=/go><input id=a name=a value="x y"><input id=b name=b type=checkbox><input id=s type=submit></form>'
GO = lambda path, kind='', body='', method='GET': [method, path, kind, body]
NOTHING = ['nothing', '', '', '']
PARTS = 'multipart/form-data; boundary='
OWN = [
    (ONE, ['c s'], GO('/go?a=x+y')),
    (ONE, ['t a \u00e9&=+', 'c b', 'e a'], GO('/go?a=x+y%C3%A9%26%3D%2B&b=on')),
    (ONE, ['t a \u00e9', 'b a 2', 'c b', 'c b', 'e a'], GO('/go?a=x+')),
    # Enter sends a form without a button only if it has a single field, and never with a button that is switched off.
    ('<form action=go><input id=a name=a>', ['t a 1', 'e a'], GO('/forms/go?a=1')),
    ('<form action=go><input id=a name=a><input name=b>', ['t a 1', 'e a'], NOTHING),
    ('<form action=go><input id=a name=a><input type=submit disabled>', ['e a'], NOTHING),
    ('<form><input id=a name=a><button name=b value=1>x</button><button name=b value=2>', ['e a'], GO('/forms/page?a=&b=1')),
    ('<form action="?x=1#y" method=POST><input id=a name=a value=1><input type=submit id=s>', ['c s'], GO('/forms/page?x=1', 'application/x-www-form-urlencoded', 'a=1', 'POST')),
    ('<form method=post enctype=multipart/form-data><input name=\'a"\' value="1"><input type=file name=f><button id=s>', ['c s'],
     GO('/forms/page?old=1', PARTS, '--BORDER\r\nContent-Disposition: form-data; name="a%22"\r\n\r\n1\r\n--BORDER\r\nContent-Disposition: form-data; name="f"; filename=""\r\nContent-Type: application/octet-stream\r\n\r\n\r\n--BORDER--\r\n', 'POST')),
    ('<form method=post enctype=text/plain><textarea name=a>1\n2</textarea><button id=s>', ['c s'], GO('/forms/page?old=1', 'text/plain', 'a=1\r\n2\r\n', 'POST')),
    ('<form action=go><input id=a name=a maxlength=3 value=12><button id=s>', ['t a 345', 'c s'], GO('/forms/go?a=123')),
    ('<form action=go><input id=a name=a required><button id=s>', ['c s'], NOTHING),
    ('<form action=go><input id=a name=a required><button id=s>', ['t a 1', 'c s'], GO('/forms/go?a=1')),
    ('<form action=go><input type=radio name=a required id=a value=1><input type=radio name=a value=2><button id=s>', ['c s', 'c a', 'c s'], GO('/forms/go?a=1')),
    # One after the other goes back to what the page said.
    ('<form action=go><input id=a name=a value=1><select id=o name=o><option>p<option selected>q</select><button id=r type=reset></button><button id=s>',
     ['t a 2', 'o o 0', 'c r', 'c s'], GO('/forms/go?a=1&o=q')),
    ('<form action=go><select multiple id=o name=o><option>p<option selected>q<option disabled>r</select><button id=s>', ['o o 0', 'o o 1', 'o o 2', 'c s'], GO('/forms/go?o=p')),
    ('<form action=go><label id=l>x<input type=checkbox name=a></label><label id=m for=b>y</label><button id=s></button></form><input type=checkbox id=b name=b form=f>', ['c l', 'c m', 'c s'], GO('/forms/go?a=on')),
    ('<form action="javascript:x()"><button id=s>', ['c s'], ['wrong', 'only addresses with http:// and https:// work', '', '']),
    ('<form action="http://127.0.0.1/' + 'x' * 2000 + f'"><input name=a value={"y" * 60}><button id=s>', ['c s'], ['wrong', 'there is too much in this form for an address', '', '']),
    ('<form method=dialog><button id=s>', ['c s'], ['wrong', 'this form does nothing without a script', '', '']),
    ('<form action=go><input name=a type=number id=a><button id=s>', ['t a x-1.5y', 'c s'], GO('/forms/go?a=-1.5')),
]


def show(wrong, amount, what):
    for case, mine, want in wrong[:6]: print(*case, f'ours:   {mine}', f'wanted: {want}\n', sep='\n')
    print(amount, what + ',', len(wrong), 'wrong')


def compare(program, cases):
    found = [[part.decode() for part in f] for f in ask(program, [(p.encode(), '\n'.join(o).encode()) for p, o, _ in cases])]
    return [((p, o), mine, want) for (p, o, want), mine in zip(cases, found) if mine != want]


def trouble(program, seed):
    """Damaged pages and orders, and too little memory. Nothing has to come of them, but the program stops if something outside is touched, or if memory gets lost."""
    c = random.Random(seed)
    cases = []
    for page, orders, _ in OWN * 30:
        page, orders = bytearray(page.encode() * c.choice([1, 1, 3])), bytearray('\n'.join(orders + c.choices(['c s', 't a ' + 'z' * 600, 'b a 3', 'e a', 'o o 1', 'c r', 'c b', 'c l'], k=5)).encode())
        for text in (page, orders):
            for _ in range(c.choice([0, 1, 5, 20])):
                at = c.randrange(len(text))
                if c.random() < .5: text[at:at + c.randint(0, 9)] = bytes(c.choice(b'<>="\' \n/az\x00\xff\xc3') for _ in range(c.randint(0, 4)))
                else: start = c.randrange(len(text)); text[at:at] = text[start:start + c.randint(1, 60)]
        cases.append((bytes(page) or b'x', bytes(orders).replace(b'\0', b'') or b'c s', c.choice([MEMORY, MEMORY, c.randrange(20000)])))
    # Many of everything
    many = 30000
    for page in (b'<form><input id=s type=submit name=a value=1><select name=b>' + b'<option selected>1' * many, b'<form id=f><button id=s></button></form>' + b'<input type=radio checked name=a form=f>' * many,
                 b'<form id=f><button id=s></button></form>' + b''.join(b'<input name=a form=f%d>' % i for i in range(many)), b'<input type=radio checked name=a>' * many + b'<form><button id=s>'):
        cases.append((page, b'c s'))
    found = ask(program, cases)
    print(len(cases), 'forms,', sum(f[0] in (b'GET', b'POST') for f in found), 'sent')


if __name__ == '__main__':
    if sys.argv[2] == 'own': show(compare(sys.argv[1], OWN), len(OWN), 'forms')
    elif sys.argv[2] == 'trouble': trouble(sys.argv[1], int(sys.argv[3]))
    else:
        for file in sys.argv[2:]: cases = [json.loads(line) for line in open(file)]; show(compare(sys.argv[1], cases), len(cases), 'forms')
