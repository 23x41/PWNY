"""Makes chains of certificates for tests/crypto/certificates.pwny, good ones and all kinds of bad ones.

Each line is a name, the bytes for the program in hexadecimal digits, and what the answer should be. `*` is anything but `right`."""
import calendar, time

spki = function('i2d_PUBKEY', ctypes.c_int, P, ctypes.POINTER(P))


def at(text):
    return calendar.timegm(time.strptime(text, '%Y-%m-%d'))


NOW = at('2027-06-15')


def case(answer, name, certificates, host='www.pwny.example', root=b'', now=NOW):
    host = host.encode()
    out = now.to_bytes(8, 'big') + bytes([len(certificates)])
    for part in (host, root, *certificates):
        out += len(part).to_bytes(2, 'big') + part
    print(name.replace(' ', '-'), out.hex(), answer)


def oid(text):
    first, second, *rest = map(int, text.split('.'))
    out = bytes([first * 40 + second])
    for n in rest:
        part = [n & 127]
        while n := n >> 7:
            part.append(n & 127 | 128)
        out += bytes(reversed(part))
    return der(6, out)


def seq(*parts):
    return der(0x30, b''.join(parts))


NULL = b'\5\0'
SHA2 = {32: '2.16.840.1.101.3.4.2.1', 48: '2.16.840.1.101.3.4.2.2', 64: '2.16.840.1.101.3.4.2.3'}


def pss_way(size, salt=None):
    hash = seq(oid(SHA2[size]), NULL)
    return seq(oid('1.2.840.113549.1.1.10'), seq(der(0xa0, hash), der(0xa1, seq(oid('1.2.840.113549.1.1.8'), hash)),
                                                 der(0xa2, der_number(salt or size))))


class Key:
    def __init__(self, kind, option=None):
        self.kind = kind
        self.key = keygen(None, None, kind, option) if option else keygen(None, None, kind)
        place = P()
        n = spki(self.key, ctypes.byref(place))
        self.public = ctypes.string_at(place, n)

    def way(self, size, pss):
        if self.kind == b'ED25519':
            return seq(oid('1.3.101.112'))
        if self.kind == b'EC':
            return seq(oid('1.2.840.10045.4.3.' + {32: '2', 48: '3', 64: '4'}[size]))
        return pss_way(size) if pss else seq(oid('1.2.840.113549.1.1.' + {32: '11', 48: '12', 64: '13'}[size]), NULL)

    def sign(self, data, size, pss):
        return sign(self.key, 0 if self.kind == b'ED25519' else size, data, pss)


def name(text):
    return seq(der(0x31, seq(oid('2.5.4.3'), der(0x0c, text.encode()))))


def date(seconds):
    t = time.gmtime(seconds)
    if t.tm_year < 2050:
        return der(0x17, time.strftime('%y%m%d%H%M%SZ', t).encode())
    return der(0x18, time.strftime('%Y%m%d%H%M%SZ', t).encode())


def extra(kind, contents, critical=False):
    return seq(oid('2.5.29.' + str(kind) if isinstance(kind, int) else kind), b'\1\1\xff' if critical else b'', der(4, contents))


def authority(below=None, yes=True):
    return extra(19, seq(b'\1\1\xff' if yes else b'', der_number(below) if below is not None else b''), True)


def dns(*names):
    return [der(0x82, n.encode()) for n in names]


def hosts(*names):
    return extra(17, seq(*(n if isinstance(n, bytes) else der(0x82, n.encode()) for n in names)))


def uses(bits, unused=0):
    return extra(15, der(3, bytes([unused, bits])), True)


def purposes(*oids):
    return extra(37, seq(*map(oid, oids)))


SERVER, CLIENT, ANY = '1.3.6.1.5.5.7.3.1', '1.3.6.1.5.5.7.3.2', '2.5.29.37.0'
SIGN_CERTIFICATES = uses(0x06, 1)


def limits(allowed=(), forbidden=()):
    return extra(30, seq(*(der(tag, b''.join(map(seq, some))) for tag, some in ((0xa0, allowed), (0xa1, forbidden)) if some)), True)


def certificate(subject, key, issuer, signer, extras=(), start='2027-01-01', end='2028-01-01', size=32, pss=False, version=2,
                way=None, inner=None, dates=None, damage=None, after=b''):
    way = way or signer.way(size, pss)
    body = seq(der(0xa0, der_number(version)) if version is not None else b'', der_number(random.getrandbits(64) + 1), inner or way,
               name(issuer), dates or seq(date(at(start)), date(at(end))), name(subject), key.public, after,
               der(0xa3, seq(*extras)) if extras else b'')
    signature = signer.sign(body, size, pss)
    if damage:
        signature = flipped(signature, damage)
    return seq(body, way, der(3, b'\0' + signature))


p256, p384 = Key(b'EC', b'P-256'), Key(b'EC', b'P-384')
others = [Key(b'EC', b'P-256') for _ in range(9)]
rsa, big_rsa, small_rsa, ed = Key(b'RSA', N(2048)), Key(b'RSA', N(4096)), Key(b'RSA', N(1024)), Key(b'ED25519')
p521 = Key(b'EC', b'P-521')
ROOT_EXTRAS = [authority(), SIGN_CERTIFICATES]
HOST = 'www.pwny.example'
UNSIGNED = "nobody we trust has signed it"


def root(key=p256, extras=ROOT_EXTRAS, called='Root', **more):
    return certificate(called, key, called, key, extras, start='2020-01-01', end='2040-01-01', **more)


def middle(extras=ROOT_EXTRAS, key=others[0], signer=p256, called='Middle', issuer='Root', **more):
    return certificate(called, key, issuer, signer, extras, **more)


def leaf(extras=(hosts(HOST),), key=others[1], signer=others[0], issuer='Middle', **more):
    return certificate('Server', key, issuer, signer, list(extras), **more)


R = root()
M = middle()
L = leaf()
chain = [L, M]
case('right', 'simple', chain, root=R)
case('right', 'without a middle', [leaf(signer=p256, issuer='Root')], root=R)
case('right', 'with the root', [L, M, R], root=R)
case(UNSIGNED, 'unknown root', [L, M, R])
case(UNSIGNED, 'middle missing', [L], root=R)
case('there is no certificate', 'none', [], root=R)
case('right', 'mixed up', [L, middle(called='Other'), R, M], root=R)
case('right', 'a broken one more', [L, b'nonsense', b'', M], root=R)
case('there are too many certificates', 'eleven', [L] + [M] * 10, root=R)
print('root-without-rights', (NOW.to_bytes(8, 'big') + b'\0' + bytes(2) + len(L).to_bytes(2, 'big') + L).hex(), "root: it isn't for signing others")

# ---- Kinds of keys ----
for label, signer in dict(p256=p256, p384=p384, rsa=rsa, big_rsa=big_rsa, ed=ed).items():
    for size in 32, 48, 64:
        for pss in (False, True) if signer.kind == b'RSA' else (False,):
            own = root(signer, size=size, pss=pss)
            good = middle(signer=signer, size=size, pss=pss)
            case('right', f'{label} {size} {pss}', [leaf(key=signer), good], root=own)
            bad = middle(signer=signer, size=size, pss=pss, damage=8 * 40 + 3)
            case('a signature is wrong', f'{label} {size} {pss} damaged', [leaf(key=signer), bad], root=own)
case('a signature is wrong', 'small key', [leaf(signer=small_rsa, issuer='Root')], root=root(small_rsa))
case('it has an unknown kind of key', 'P-521', [leaf(key=p521), M], root=R)
case('a signature is wrong', 'other key', [leaf(signer=others[5]), M], root=R)
unsafe = "it's signed in a way that is unsafe or unknown"
for label, way in {'SHA-1': seq(oid('1.2.840.113549.1.1.5'), NULL), 'MD5': seq(oid('1.2.840.113549.1.1.4'), NULL),
                   'ECDSA SHA-1': seq(oid('1.2.840.10045.4.1')), 'no NULL': seq(oid('1.2.840.113549.1.1.11')),
                   'short salt': pss_way(32, 20), 'nothing': seq()}.items():
    case(unsafe, label, [leaf(way=way), M], root=R)
case("it's broken", 'two ways', [leaf(inner=seq(oid('1.2.840.10045.4.3.3'))), M], root=R)
case('a signature is wrong', 'way of another key', [leaf(way=rsa.way(32, False)), M], root=R)

case('somebody who signed it has an unknown kind of key', 'root with P-521', [leaf(signer=p256, issuer='Root')], root=root(p521))

# ---- Dates ----
early, late = "it isn't valid yet", 'it has run out'
first, last = at('2027-01-01'), at('2028-01-01')
for answer, now in (early, first - 1), ('right', first), ('right', last), (late, last + 1), (early, 0), (late, 2**40):
    case(answer, f'at {now}', chain, root=R, now=now)
another_time = 'somebody who signed it was only trusted at another time'
case(another_time, 'old middle', [L, middle(start='2025-01-01', end='2027-06-14')], root=R)
case(another_time, 'young middle', [L, middle(start='2027-06-16')], root=R)
case(another_time, 'old root', chain, root=certificate('Root', p256, 'Root', p256, ROOT_EXTRAS, '2020-01-01', '2027-06-14'))
case('right', 'until 2050', [leaf(end='2050-01-01'), M], root=R)
case('right', 'until 9999', [leaf(dates=seq(date(first), der(0x18, b'99991231235959Z'))), M], root=R)
case('right', 'leap day', [leaf(dates=seq(der(0x17, b'240229000000Z'), date(last))), M], root=R)
case('right', 'from 1970', [leaf(dates=seq(der(0x17, b'700101000000Z'), date(last))), M], root=R)
for text in ('230229000000Z', '270431000000Z', '271301000000Z', '270001000000Z', '270100000000Z', '270132000000Z', '270101240000Z',
             '270101006000Z', '270101000060Z', '27010100000Z', '2701010000Z', '270101000000', '270101000000+', '270101000000+0100',
             '2701010000 0Z', '', 'ZZZZZZZZZZZZZ', '27-1-1-0-0-0Z', '690101000000Z'):
    case("it's broken", f'date {text.replace(" ", "_")}', [leaf(dates=seq(der(0x17, text.encode()), date(last))), M], root=R)
case("it's broken", 'long date of the wrong kind', [leaf(dates=seq(date(first), der(0x17, b'20280101000000Z'))), M], root=R)
case("it's broken", 'three dates', [leaf(dates=seq(date(first), date(last), date(last))), M], root=R)

# ---- Names ----
other_name = "it's for another name"
for host, names, good in [
    ('www.pwny.example', ['www.pwny.example'], True), ('WWW.Pwny.Example', ['www.pwny.example'], True),
    ('www.pwny.example.', ['www.pwny.example'], True), ('www.pwny.example', ['a.example', 'WWW.PWNY.EXAMPLE'], True),
    ('www.pwny.example', ['*.pwny.example'], True), ('pwny.example', ['*.pwny.example'], False),
    ('a.www.pwny.example', ['*.pwny.example'], False), ('.pwny.example', ['*.pwny.example'], False),
    ('www.pwny.example', ['pwny.example'], False), ('www.pwny.example', ['ww.pwny.example'], False),
    ('www.pwny.example', ['w*.pwny.example'], False), ('www.pwny.example', ['*w.pwny.example'], False),
    ('www.pwny.example', ['www.*.example'], False), ('www.pwny.example', ['*.*.example'], False),
    ('pwny.example', ['*.example'], False), ('www.pwny.example', ['*'], False), ('www.pwny.example', ['*.'], False),
    ('www.pwny.example', [''], False), ('', [''], False), ('', ['a'], False), ('www.pwny.example', ['www.pwny.example\0.evil.example'], False),
    ('www.pwny.example\0.evil.example', ['www.pwny.example'], False), ('xwww.pwny.example', ['www.pwny.example'], False),
    ('www.pwny.example', ['www.pwny.example.'], False), ('10.0.2.2', ['10.0.2.2'], False), ('10.0.2.2', [der(0x87, bytes([10, 0, 2, 2]))], True),
    ('10.0.2.2', [der(0x87, bytes([10, 0, 2, 3]))], False), ('10.0.2.2', [der(0x87, bytes([10, 0, 2]))], False),
    ('10.0.2.2', ['*.0.2.2'], False), ('10.0.2.2', [der(0x87, bytes(12) + bytes([10, 0, 2, 2]))], False),
    ('10.0.2.256', ['10.0.2.256'], True), ('www.pwny.example', [der(0x81, b'www.pwny.example')], False),
    ('www.pwny.example', [der(0x86, b'https://www.pwny.example/'), der(0x81, b'a@b'), 'www.pwny.example'], True),
    ('www.pwny.example', [der(0x87, b'www.pwny.example')], False),
]:
    case('right' if good else other_name, f'host {host!r} {names}'.replace(' ', ''), [leaf([hosts(*names)]), M], host, root=R)
case(other_name, 'no names', [leaf([purposes(SERVER)]), M], root=R)
case(other_name, 'no extras', [leaf([]), M], root=R)
case(other_name, 'only the old name', [certificate(HOST, others[1], 'Middle', others[0], [purposes(SERVER)]), M], root=R)
case("it's broken", 'empty list of names', [leaf([hosts()]), M], root=R)

# ---- What each may be used for ----
no_right = "somebody who signed it isn't allowed to sign"
case(no_right, 'signed by a server', [leaf(signer=others[1], issuer='Server', key=others[2]), L, M], root=R)
case(no_right, 'no authority', [L, middle([authority(yes=False)])], root=R)
case(no_right, 'no extras at all', [L, middle([])], root=R)
case(no_right, 'may not sign', [L, middle([authority(), uses(0x80, 7)])], root=R)
case('right', 'middle without uses', [L, middle([authority()])], root=R)
case("it isn't for web servers", 'only for clients', [leaf([hosts(HOST), purposes(CLIENT)]), M], root=R)
case('right', 'for servers and clients', [leaf([hosts(HOST), purposes(CLIENT, SERVER)]), M], root=R)
case('right', 'for anything', [leaf([hosts(HOST), purposes(ANY)]), M], root=R)
case("it's broken", 'for nothing', [leaf([hosts(HOST), purposes()]), M], root=R)
case("somebody who signed it can't do so for web servers", 'middle for clients', [L, middle(ROOT_EXTRAS + [purposes(CLIENT)])], root=R)
case('right', 'middle for servers', [L, middle(ROOT_EXTRAS + [purposes(SERVER)])], root=R)
case('right', 'key for signing', [leaf([hosts(HOST), uses(0x80, 7)]), M], root=R)
case("its key isn't for signing", 'key for something else', [leaf([hosts(HOST), uses(0x20, 5)]), M], root=R)
matters = "something in it matters, and isn't known here"
case(matters, 'unknown and critical', [leaf([hosts(HOST), extra('1.2.3.4', b'\5\0', True)]), M], root=R)
case('right', 'unknown', [leaf([hosts(HOST), extra('1.2.3.4', b'\5\0')]), M], root=R)
case('right', 'rules', [leaf([hosts(HOST), extra(32, seq(seq(oid('2.23.140.1.2.1'))), True)]), M], root=R)
for kind, contents in (17, seq(*dns('a.example'))), (19, seq()), (15, der(3, b'\7\x80')), (37, seq(oid(SERVER))):
    case("it's broken", f'twice {kind}', [leaf([hosts(HOST), extra(kind, contents), extra(kind, contents)]), M], root=R)

# ---- Long ways ----
def way_of(count, below):
    """A server, and `count` others up to the root. `below` is what each says about how many may come after it."""
    out, issuer, signer = [], 'Root', p256
    for i in range(count):
        key = others[2 + i]
        out.insert(0, middle([authority(below(i)), SIGN_CERTIFICATES], key, signer, f'Number {i}', issuer))
        issuer, signer = f'Number {i}', key
    return [leaf(signer=signer, issuer=issuer)] + out


too_many = 'there are too many in between'
for count in 1, 2, 3, 6:
    case('right', f'{count} in between', way_of(count, lambda i: None), root=R)
    case('right', f'{count} in between and just enough', way_of(count, lambda i: count - 1 - i), root=R)
    if count > 1:
        case(too_many, f'{count} in between and one too many', way_of(count, lambda i: count - 2 if i == 0 else None), root=R)
case(too_many, 'root allows none', way_of(1, lambda i: None), root=root(extras=[authority(0), SIGN_CERTIFICATES]))
case('right', 'root allows none and there is none', [leaf(signer=p256, issuer='Root')], root=root(extras=[authority(0), SIGN_CERTIFICATES]))
# Two that signed each other, and many with the same name
a, b = others[2], others[3]
circle = [leaf(signer=a, issuer='A'), middle(key=a, signer=b, called='A', issuer='B'), middle(key=b, signer=a, called='B', issuer='A')]
case('*', 'a circle', circle, root=R)
case('right', 'a circle with a way out', circle + [middle(key=b, called='B')], root=R)
same = [middle(key=a, signer=a, called='A', issuer='A') for _ in range(9)]
case('*', 'nine times the same', [leaf(signer=a, issuer='A')] + same, root=R)
case('right', 'the first way ends', [L, middle(signer=others[4], issuer='Nobody'), M], root=R)
case('right', 'the first one is old', [L, middle(end='2027-02-01'), M], root=R)
case("it's only signed by itself", 'signed by itself', [certificate('Server', others[1], 'Server', others[1], [hosts(HOST)])], root=R)

# ---- Limits for names ----
limited = "somebody who signed it can't do so for this name"
address = lambda a, m: der(0x87, bytes(a) + bytes(m))
ten = address([10, 0, 0, 0], [255, 0, 0, 0])
for label, names, allowed, forbidden, good in [
    ('allowed', [HOST], dns('pwny.example'), [], True), ('itself', [HOST], dns(HOST), [], True), ('all', [HOST], dns(''), [], True),
    ('capitals', [HOST], dns('PWNY.example'), [], True), ('dot', [HOST], dns('.pwny.example'), [], True),
    ('dot and itself', [HOST, 'pwny.example'], dns('.pwny.example'), [], False), ('part of a word', [HOST], dns('wny.example'), [], False),
    ('another', [HOST], dns('other.example'), [], False), ('two', [HOST], dns('other.example', 'example'), [], True),
    ('one of the names', [HOST, 'www.other.example'], dns('pwny.example'), [], False), ('forbidden', [HOST], [], dns('pwny.example'), False),
    ('forbidden and allowed', [HOST], dns('example'), dns('pwny.example'), False), ('another forbidden', [HOST], [], dns('a.pwny.example'), True),
    ('star', ['*.pwny.example'], dns('pwny.example'), [], True), ('star too wide', ['*.pwny.example'], dns(HOST), [], False),
    ('star over forbidden', ['*.pwny.example'], [], dns('secret.pwny.example'), False), ('addresses', [HOST], [ten], [], True),
    ('address too', [HOST, der(0x87, bytes([10, 1, 2, 3]))], [ten], [], True), ('wrong address', [HOST, der(0x87, bytes([11, 1, 2, 3]))], [ten], [], False),
    ('forbidden address', [HOST, der(0x87, bytes([10, 1, 2, 3]))], [], [ten], False), ('all IPv6 forbidden', [HOST], [], [address(bytes(16), bytes(16))], True),
    ('owner', [HOST], [der(0xa4, name('Server'))], [], False), ('mail', [HOST], [der(0x81, b'example')], [], True),
    ('broken address', [HOST], [der(0x87, b'\1\2\3')], [], False),
]:
    m = middle(ROOT_EXTRAS + [limits(allowed, forbidden)])
    case('right' if good else limited, f'limit {label}', [leaf([hosts(*names)]), m], root=R)
case(limited, 'limit of the root', chain, root=root(extras=ROOT_EXTRAS + [limits(dns('other.example'))]))

# ---- Broken ones ----
case("it's of an old kind", 'version 1', [leaf([], version=None), M], root=R)
case("it's of an old kind", 'version 2', [leaf(version=1), M], root=R)
case("it's broken", 'something after the key', [leaf(after=der(0x81, b'\0abc')), M], root=R)
for cut in 0, 1, 2, 3, 4, 10, 50, 100, 200, len(L) - 1:
    case("it's broken", f'cut at {cut}', [L[:cut], M], root=R)
case("it's broken", 'one byte more', [L + b'\0', M], root=R)
for i in range(200):
    # One wrong bit anywhere, and nobody has signed that.
    case('*', f'bit in the server {i}', [flipped(L, random.randrange(len(L) * 8)), M], root=R)
    case('*', f'bit in the middle {i}', [L, flipped(M, random.randrange(len(M) * 8))], root=R)
for i in range(300):
    # Lengths and kinds that are wrong, but signed by somebody we trust. They only have to do no harm.
    parts = bytearray(b''.join([hosts(HOST), authority(1), uses(0x86, 1), purposes(SERVER), limits(dns('example'), [ten])]))
    for _ in range(random.randrange(1, 4)):
        parts[random.randrange(len(parts))] = random.choice([0, 1, 2, 0x30, 0x7f, 0x80, 0x81, 0x82, 0x84, 0xff, random.randrange(256)])
    case('?', f'nonsense {i}', [leaf([bytes(parts)]), middle(ROOT_EXTRAS + [bytes(parts)])], root=R)

# ---- Real ones, with Mozilla's list ----
import base64
when = at('2026-12-31')
for line in REAL.split('\n'):
    if line:
        host, *some = line.split(' ')
        some = [base64.b64decode(c) for c in some]
        case('right', f'real {host}', some, host, now=when)
        case('right', f'real {host} turned around', some[:1] + some[:0:-1], host, now=when)
        case(other_name, f'real {host} for another', some, 'pwny.example', now=when)
        case(late, f'real {host} later', some, host, now=at('2028-12-31'))
        case('*', f'real {host} alone', some[:1], host, now=when)
        case('*', f'real {host} changed', [flipped(some[0], 8 * len(some[0]) - 9)] + some[1:], host, now=when)
