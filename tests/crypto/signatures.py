"""Makes signatures for tests/crypto/signatures.pwny: good ones from OpenSSL and the standards, and forged ones.

Each line is what the answer should be, a name, and the bytes for the program in hexadecimal digits."""
import ctypes, ctypes.util, hashlib, random

random.seed(29)
lib = ctypes.CDLL(ctypes.util.find_library('crypto'))
P, N, T = ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p


def function(name, result, *arguments):
    f = getattr(lib, name)
    f.restype, f.argtypes = result, arguments
    return f


keygen = lib.EVP_PKEY_Q_keygen
keygen.restype = P
public_bytes = function('EVP_PKEY_get1_encoded_public_key', N, P, ctypes.POINTER(P))
raw_public = function('EVP_PKEY_get_raw_public_key', ctypes.c_int, P, T, ctypes.POINTER(N))
get_number = function('EVP_PKEY_get_bn_param', ctypes.c_int, P, T, ctypes.POINTER(P))
to_hex = function('BN_bn2hex', T, P)
new_context = function('EVP_MD_CTX_new', P)
digest = function('EVP_get_digestbyname', P, T)
start = function('EVP_DigestSignInit', ctypes.c_int, P, ctypes.POINTER(P), P, P, P)
option = function('EVP_PKEY_CTX_ctrl_str', ctypes.c_int, P, T, T)
finish = function('EVP_DigestSign', ctypes.c_int, P, T, ctypes.POINTER(N), T, N)

NAMES = {0: None, 32: 'sha256', 48: 'sha384', 64: 'sha512'}


def sign(key, size, message, pss=False):
    context, more, room, length = new_context(), P(), ctypes.create_string_buffer(600), N(600)
    md = digest(NAMES[size].encode()) if size else None
    assert start(context, ctypes.byref(more), md, None, key) == 1
    if pss:
        assert option(more, b'rsa_padding_mode', b'pss') == 1 and option(more, b'rsa_pss_saltlen', b'digest') == 1
    assert finish(context, room, ctypes.byref(length), message, len(message)) == 1
    return room.raw[:length.value]


def encoded(key):
    at = P()
    n = public_bytes(key, ctypes.byref(at))
    return ctypes.string_at(at, n)


def encoded_ed(key):
    room = ctypes.create_string_buffer(32)
    assert raw_public(key, room, ctypes.byref(N(32))) == 1
    return room.raw


def number(key, name):
    at = P()
    assert get_number(key, name, ctypes.byref(at)) == 1
    return int(to_hex(at), 16)


def case(right, name, kind, size, key, second, message, signature):
    out = kind.encode() + bytes([size])
    for part in key, second, message, signature:
        out += len(part).to_bytes(2, 'big') + part
    print('right' if right else 'wrong', name.replace(' ', '-'), out.hex())


def raw(n, size=None):
    return n.to_bytes(size or max(1, (n.bit_length() + 7) // 8), 'big')


def flipped(data, bit):
    out = bytearray(data)
    out[bit // 8] ^= 1 << bit % 8
    return bytes(out)


def some_flips(right_case, count):
    """The same case with single bits changed, in each of its parts."""
    name, kind, size, key, second, message, signature = right_case
    for part in range(4):
        data = [key, second, message, signature][part]
        for _ in range(count if data else 0):
            parts = [key, second, message, signature]
            bit = random.randrange(len(data) * 8)
            parts[part] = flipped(data, bit)
            case(False, f'{name} with bit {bit} of part {part}', kind, size, *parts)


def message():
    return random.randbytes(random.randrange(300))


# ---- ECDSA ----

def der(tag, inside):
    n = len(inside)
    return bytes([tag]) + (bytes([n]) if n < 128 else bytes([0x80 + len(raw(n))]) + raw(n)) + inside


def der_number(n):
    b = raw(n)
    return der(2, b'\0' + b if b[0] > 127 else b)


def pair(r, s):
    return der(0x30, der_number(r) + der_number(s))


class Curve:
    def __init__(self, kind, name, size, p, n, b, x, y):
        self.kind, self.name, self.size, self.p, self.n, self.b, self.start = kind, name, size, p, n, b, (x, y)

    def add(self, a, b):
        if a is None or b is None:
            return a or b
        if a[0] == b[0]:
            if (a[1] + b[1]) % self.p == 0:
                return None
            m = (3 * a[0] * a[0] - 3) * pow(2 * a[1], -1, self.p)
        else:
            m = (b[1] - a[1]) * pow(b[0] - a[0], -1, self.p)
        x = (m * m - a[0] - b[0]) % self.p
        return x, (m * (a[0] - x) - a[1]) % self.p

    def times(self, k, a):
        out = None
        while k:
            if k & 1:
                out = self.add(out, a)
            a, k = self.add(a, a), k >> 1
        return out

    def key(self, a):
        return b'\4' + raw(a[0], self.size) + raw(a[1], self.size)

    def hash(self, size, text):
        return int.from_bytes(hashlib.new(NAMES[size], text).digest()[:self.size], 'big')

    def sign(self, d, k, size, text):
        r = self.times(k, self.start)[0] % self.n
        return r, pow(k, -1, self.n) * (self.hash(size, text) + r * d) % self.n


P256 = Curve('e', b'P-256', 32, 2**256 - 2**224 + 2**192 + 2**96 - 1,
             0xffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551,
             0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b,
             0x6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296,
             0x4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5)
P384 = Curve('E', b'P-384', 48, 2**384 - 2**128 - 2**96 + 2**32 - 1,
             0xffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52973,
             0xb3312fa7e23ee7e4988e056be3f82d19181d9c6efe8141120314088f5013875ac656398d8a2ed19d2a85c8edd3ec2aef,
             0xaa87ca22be8b05378eb1c71ef320ad746e1d3b628ba79b9859f741e082542a385502f25dbf55296c3a545e3872760ab7,
             0x3617de4a96262c6f5d9e98bf9292dc29f8f41dbd289a147ce9da3113b5f0b8c00a60b1ce1d7e819d7a431d7c90ea0e5f)

# From RFC 6979
case(True, 'RFC 6979', 'e', 32,
     bytes.fromhex('0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6'
                   '7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299'), b'', b'sample',
     pair(0xefd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716,
          0xf7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8))

for c in P256, P384:
    for i in range(12):
        size = [32, 48, 64][i % 3]
        key, text = keygen(None, None, b'EC', c.name), message()
        good = f'{c.name.decode()} {i}', c.kind, size, encoded(key), b'', text, sign(key, size, text)
        case(True, *good)
        some_flips(good, 4)
    # Keys and numbers that lead to adding a point to itself, or to its opposite
    n = c.n
    for d in 1, 2, 3, n - 1, n - 2, (n + 1) // 2:
        for k in 1, 2, 3, n - 1, n - 2, 0x10000:
            r, s = c.sign(d, k, 32, b'e2 to e4')
            key = c.key(c.times(d, c.start))
            if s:
                case(True, f'key {d} number {k}', c.kind, 32, key, b'', b'e2 to e4', pair(r, s))
                case(False, f'key {d} number {k} and one more', c.kind, 32, key, b'', b'e2 to e4', pair(r, s % (n - 1) + 1))
    # The sum is no point at all: e + r * d is 0.
    e = c.hash(32, b'e2 to e4')
    r = 12345
    d = -e * pow(r, -1, n) % n
    case(False, 'nothing', c.kind, 32, c.key(c.times(d, c.start)), b'', b'e2 to e4', pair(r, 6789))
    # A point whose x is more than the order, so r is x - order
    x = n
    while True:
        x += 1
        y = pow(x**3 - 3 * x + c.b, (c.p + 1) // 4, c.p)
        if y * y % c.p == (x**3 - 3 * x + c.b) % c.p and x > n + 1:
            break
    r, s = x - n, 987654321
    turned = pow(r, -1, n)
    q = c.add(c.times(s * turned % n, (x, y)), c.times(-e * turned % n, c.start))
    case(True, 'large x', c.kind, 32, c.key(q), b'', b'e2 to e4', pair(r, s))
    case(False, 'r too large', c.kind, 32, c.key(q), b'', b'e2 to e4', pair(x, s))
    case(False, 's too large', c.kind, 32, c.key(q), b'', b'e2 to e4', pair(r, s + n))
    # Other ways to write it down
    d, k = 1234567, 7654321
    r, s = c.sign(d, k, 32, b'e2 to e4')
    point = c.times(d, c.start)
    key, right = c.key(point), pair(r, s)
    case(True, 'written well', c.kind, 32, key, b'', b'e2 to e4', right)
    case(True, 'other s', c.kind, 32, key, b'', b'e2 to e4', pair(r, n - s))
    inside = der_number(r) + der_number(s)
    for name, signature in {
        'empty': b'', 'one byte': b'\x30', 'nothing inside': b'\x30\0', 'r alone': der(0x30, der_number(r)),
        'one number more': der(0x30, inside + der_number(1)), 'bytes after it': right + b'\0', 'too short': right[:-1],
        'bytes inside after it': der(0x30, inside + b'\0'), 'long length': b'\x30\x81' + raw(len(inside)) + inside,
        'longer length': b'\x30\x82\0' + raw(len(inside)) + inside, 'open length': b'\x30\x80' + inside + b'\0\0',
        'huge length': b'\x30\x84\xff\xff\xff\xff' + inside, 'very huge length': b'\x30\x88' + b'\xff' * 8 + inside,
        'zero in front': der(0x30, der(2, b'\0\0' + raw(r)) + der_number(s)),
        'negative': der(0x30, der(2, raw(r | 1 << c.size * 8 - 1)) + der_number(s)), 'empty number': der(0x30, der(2, b'') + der_number(s)),
        'r is 0': pair(0, s), 's is 0': pair(r, 0), 'both are 0': pair(0, 0), 'r is the order': pair(n, s), 's is the order': pair(r, n),
        'swapped': pair(s, r), 'r is long': pair(r + n * 2**64, s), 'other list': b'\x31' + right[1:],
    }.items():
        case(False, name, c.kind, 32, key, b'', b'e2 to e4', signature)
    x, y = point
    for name, other in {
        'empty key': b'', 'short key': key[:-1], 'long key': key + b'\0', 'packed key': bytes([2 + y % 2]) + raw(x, c.size),
        'mixed key': bytes([6 + y % 2]) + key[1:], 'key of zeros': b'\4' + bytes(2 * c.size), 'opposite key': c.key((x, c.p - y)),
        'key beside the curve': c.key((x, y ^ 1)), 'x is the prime': c.key((c.p, y)), 'y is the prime': c.key((x, c.p)),
    }.items():
        case(False, name, c.kind, 32, other, b'', b'e2 to e4', right)
    # x and y too large by the prime, where that still fits
    small = 0
    while pow(small**3 - 3 * small + c.b, (c.p - 1) // 2, c.p) != 1:
        small += 1
    case(False, 'x too large', c.kind, 32, c.key((small + c.p, pow(small**3 - 3 * small + c.b, (c.p + 1) // 4, c.p))), b'', b'', right)


# ---- RSA ----

def packed(size, text, prefix=None):
    names = {32: '3031300d060960864801650304020105000420', 48: '3041300d060960864801650304020205000430',
             64: '3051300d060960864801650304020305000440'}
    return (bytes.fromhex(names[size]) if prefix is None else prefix) + hashlib.new(NAMES[size], text).digest()


def mask(seed, length, size):
    out = b''
    while len(out) < length:
        out += hashlib.new(NAMES[size], seed + raw(len(out) // size, 4)).digest()
    return out[:length]


def pss(bits, size, text, salt=None, one=b'\1', zero=0, last=b'\xbc', high=0):
    salt = random.randbytes(size) if salt is None else salt
    length = (bits + 6) // 8
    h = hashlib.new(NAMES[size], bytes(8) + hashlib.new(NAMES[size], text).digest() + salt).digest()
    rest = length - size - 1
    data = bytearray((bytes(rest - len(salt) - 1) + one + salt))
    if zero:
        data[zero] = 1
    out = bytearray(a ^ b for a, b in zip(data, mask(h, rest, size)))
    out[0] = out[0] & 0xff >> 8 * length - (bits - 1) | high
    return bytes(out) + h + last


def prime_number(bits):
    small = [p for p in range(3, 2000, 2) if all(p % q for q in range(3, p, 2))]
    while True:
        p = random.getrandbits(bits) | 3 << bits - 2 | 1
        if all(p % q for q in small) and p % 65537 != 1 and all(pow(a, p - 1, p) == 1 for a in (2, 3, 5)):
            return p


def rsa_key(bits):
    """OpenSSL makes no keys of odd sizes. With 2049 bits, PSS leaves out the first byte."""
    if bits % 8 == 0:
        key = keygen(None, None, b'RSA', N(bits))
        return key, *(number(key, name) for name in (b'n', b'e', b'd'))
    p, q = prime_number(bits - 1024), prime_number(1024)
    return None, p * q, 65537, pow(65537, -1, (p - 1) * (q - 1))


for bits in 2048, 2049, 2055, 3072, 4096:
    key, n, e, d = rsa_key(bits)
    assert n.bit_length() == bits
    text, length = b'e2 to e4', (bits + 7) // 8
    for size in (32, 48, 64) if key else ():
        for kind in 'rp':
            text = message()
            good = f'RSA {bits} {size} {kind}', kind, size, raw(n), raw(e), text, sign(key, size, text, kind == 'p')
            case(True, *good)
            some_flips(good, 2)
            case(False, 'the other way', 'rp'[kind == 'r'], *good[2:])

    def own(right, name, kind, shown, size=32, key=raw(n), second=raw(e)):
        case(right, f'{bits} {name}', kind, size, key, second, text, raw(pow(int.from_bytes(shown, 'big'), d, n), length))

    size = 32
    inside = packed(32, text)
    fill = lambda inside: b'\0\1' + b'\xff' * (length - len(inside) - 3) + b'\0' + inside
    own(True, 'made here', 'r', fill(inside))
    own(True, 'zeros before the key', 'r', fill(inside), key=b'\0' + raw(n), second=b'\0' + raw(e))
    own(False, 'short fill', 'r', b'\0\1' + b'\xff' * 8 + b'\0' + inside + bytes(length - len(inside) - 11))
    own(False, 'something after it', 'r', fill(inside + b'\0'))
    own(False, 'kind 2', 'r', b'\0\2' + fill(inside)[2:])
    own(False, 'kind 0', 'r', b'\0\0' + fill(inside)[2:])
    own(False, 'a hole in the fill', 'r', flipped(fill(inside), 8 * 20))
    own(False, 'no end of the fill', 'r', b'\0\1' + b'\xff' * (length - len(inside) - 2) + inside)
    own(False, 'only the hash', 'r', fill(inside[19:]))
    own(False, 'without NULL', 'r', fill(packed(32, text, bytes.fromhex('302f300b0609608648016503040201') + b'\4\x20')))
    own(False, 'name of another hash', 'r', fill(packed(32, text, bytes.fromhex('3031300d060960864801650304020205000420'))))
    own(True, 'made here', 'p', pss(bits, 32, text))
    own(True, 'salt of zeros', 'p', pss(bits, 32, text, bytes(32)))
    own(False, 'no salt', 'p', pss(bits, 32, text, b''))
    own(False, 'short salt', 'p', pss(bits, 32, text, bytes(31)))
    own(False, 'long salt', 'p', pss(bits, 32, text, bytes(33)))
    own(False, 'no 1 before the salt', 'p', pss(bits, 32, text, one=b'\0'))
    own(False, '2 before the salt', 'p', pss(bits, 32, text, one=b'\2'))
    own(False, 'a hole in the zeros', 'p', pss(bits, 32, text, zero=40))
    own(False, 'wrong end', 'p', pss(bits, 32, text, last=b'\xcc'))
    if bits % 8 != 1:
        # With a bit above what is used. The number may not get larger than the key, so the bits below it are 0.
        shown = pss(bits, 32, text)
        top = 1 << 8 * len(shown) - (8 * len(shown) - bits + 1)
        value = int.from_bytes(shown, 'big') | top
        if value < n:
            own(False, 'a bit too high', 'p', raw(value, length))
    else:
        value = int.from_bytes(pss(bits, 32, text), 'big') | 1 << bits - 1
        if value < n:
            own(False, 'first byte is not 0', 'p', raw(value, length))
    signature = raw(pow(int.from_bytes(fill(inside), 'big'), d, n), length)
    whole = int.from_bytes(signature, 'big')
    case(False, 'a byte more', 'r', 32, raw(n), raw(e), text, b'\0' + signature)
    case(False, 'a byte less', 'r', 32, raw(n), raw(e), text, signature[1:])
    case(False, 'no signature', 'r', 32, raw(n), raw(e), text, b'')
    if whole + n < 1 << length * 8:
        case(False, 'larger than the key', 'r', 32, raw(n), raw(e), text, raw(whole + n, length))
    for name, k, power in (('even key', raw(n + 1), raw(e)), ('no key', b'', raw(e)), ('key of zeros', bytes(length), raw(e)),
                           ('no power', raw(n), b''), ('power 0', raw(n), b'\0'), ('even power', raw(n), raw(e + 1)),
                           ('huge power', raw(n), raw(e + (n - 1) * 2)), ('power 5 bytes', raw(n), raw(2**32 + 1))):
        case(False, name, 'r', 32, k, power, text, signature)
    # With the power 1, everybody can sign.
    case(False, 'power 1', 'r', 32, raw(n), b'\1', text, fill(inside))
    for zero in 0, 1, n - 1:
        for kind in 'rp':
            case(False, 'signature 0 or 1', kind, 32, raw(n), raw(e), text, raw(zero, length))

key = keygen(None, None, b'RSA', N(1024))
case(False, 'key too short', 'r', 32, raw(number(key, b'n')), raw(number(key, b'e')), b'a', sign(key, 32, b'a'))
case(False, 'key too long', 'r', 32, b'\xff' * 513, b'\3', b'a', bytes(513))

# ---- Ed25519 ----

# From RFC 8032
key = bytes.fromhex('d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a')
signature = bytes.fromhex('e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b')
case(True, 'RFC 8032', 'd', 0, key, b'', b'', signature)
order = 2**252 + 27742317777372353535851937790883648493
for i in range(25):
    key, text = keygen(None, None, b'ED25519'), random.randbytes(i * 13)
    signature = sign(key, 0, text)
    good = f'Ed25519 {i}', 'd', 0, encoded_ed(key), b'', text, signature
    case(True, *good)
    some_flips(good, 4)
    s = int.from_bytes(signature[32:], 'little')
    case(False, 's too large', *good[1:6], signature[:32] + (s + order).to_bytes(32, 'little'))
prime = 2**255 - 19
for name, y in ('y is the prime', prime), ('y is 1 too large', prime + 1), ('x is 0 but negative', 1 | 1 << 255), ('no such point', 2):
    # R is nothing and s is 0, which would fit if the key counted as nothing.
    case(False, name, 'd', 0, y.to_bytes(32, 'little'), b'', b'', (1).to_bytes(32, 'little') + bytes(32))
case(True, 'the key is nothing', 'd', 0, (1).to_bytes(32, 'little'), b'', b'', (1).to_bytes(32, 'little') + bytes(32))
case(False, 'R is written differently', 'd', 0, (1).to_bytes(32, 'little'), b'', b'', (prime + 1).to_bytes(32, 'little') + bytes(32))
