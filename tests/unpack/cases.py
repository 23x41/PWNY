"""Packs data in every way that zlib has, and in some that it never uses, damages it, and compares what os/deflate.pwny makes of it with zlib.
Usage: cases.py PROGRAM [SEED]"""
import random, struct, subprocess, sys, threading, time, zlib

GZIP, ZLIB, BARE = 1, 2, 3
WINDOW = {GZIP: 31, ZLIB: 15, BARE: -15}
chance = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1)


def by_zlib(kind, data):
    """What zlib unpacks, and whether that is all. One byte at a time, so that what came before a mistake counts."""
    out, whole = bytearray(), False
    while True:
        d = zlib.decompressobj(WINDOW[kind])
        at = 0
        try:
            step = 1 if len(data) < 20000 else len(data)
            while at < len(data) and not d.eof:
                out += d.decompress(data[at:at + step])
                at += step
        except zlib.error as e:
            return out, False, str(e)
        if not d.eof:
            return out, whole and len(data) < 2, 'too short'
        data = d.unused_data + data[at:]
        whole = kind == GZIP
        if kind != GZIP or not data.startswith(b'\x1f\x8b'):
            return out, True, ''


class Bits:
    """Writes DEFLATE by hand, for what zlib never does."""
    def __init__(self): self.bits = []
    def number(self, value, count): self.bits += [value >> i & 1 for i in range(count)]; return self
    def code(self, value, count): self.bits += [value >> i & 1 for i in reversed(range(count))]; return self
    def letter(self, n):
        if n < 144: return self.code(0x30 + n, 8)
        if n < 256: return self.code(0x190 + n - 144, 9)
        if n < 280: return self.code(n - 256, 7)
        return self.code(0xc0 + n - 280, 8)
    def repeat(self, length, distance):
        for table, value, put, base in (LENGTHS, length, self.letter, 257), (DISTANCES, distance, lambda n: self.code(n, 5), 0):
            # 258 has a code of its own.
            i = max(i for i, (start, _) in enumerate(table) if start <= value)
            put(base + i); self.number(value - table[i][0], table[i][1])
        return self
    def codes(self, letters, distances, first=None):
        """The start of a block with these lengths, written out one by one with codes of 4 or 5 bits."""
        first = first or [4] * 13 + [5] * 6
        order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15]
        self.number(len(letters) - 257, 5).number(len(distances) - 1, 5).number(15, 4)
        for i in order: self.number(first[i], 3)
        codes = canonical(first)
        for length in letters + distances: self.code(*codes[length])
        return self
    def bytes(self):
        bits = self.bits + [0] * (-len(self.bits) % 8)
        return bytes(sum(bit << k for k, bit in enumerate(bits[i:i + 8])) for i in range(0, len(bits), 8))


def canonical(lengths):
    code, codes = 0, {}
    for length in range(1, 16):
        for i, n in enumerate(lengths):
            if n == length: codes[i] = (code, length); code += 1
        code <<= 1
    return codes


def table(first, bits):
    out = []
    for b in bits: out.append((first, b)); first += 1 << b
    return out


LENGTHS = table(3, [0] * 8 + [1] * 4 + [2] * 4 + [3] * 4 + [4] * 4 + [5] * 5)[:28] + [(258, 0)]
DISTANCES = table(1, [0, 0] + [b for b in range(14) for _ in 'ab'][:28])
assert LENGTHS[27] == (227, 5) and DISTANCES[29] == (24577, 13)


def texts():
    words = [bytes(chance.randrange(97, 123) for _ in range(chance.randrange(2, 9))) for _ in range(300)]
    yield b''
    yield b'a'
    yield b'a' * 100000
    yield bytes(range(256)) * 300
    yield b' '.join(chance.choice(words) for _ in range(40000))
    yield chance.randbytes(90000)
    # Repeats from as far back as possible
    far = chance.randbytes(32768)
    yield far * 4
    yield far[:32500] * 5
    # How often each letter comes grows as fast as it can, which needs codes of 15 bits.
    a, b, skewed = 1, 1, []
    for i in range(24): skewed += [i] * a; a, b = b, a + b
    chance.shuffle(skewed)
    yield bytes(skewed)
    for _ in range(12):
        size = chance.choice([10, 300, 5000, 70000])
        text = bytearray()
        while len(text) < size:
            kind = chance.randrange(4)
            if kind == 0: text += chance.randbytes(chance.randrange(200))
            elif kind == 1: text += chance.randbytes(1) * chance.randrange(2000)
            elif kind == 2: text += b' '.join(chance.choice(words) for _ in range(50))
            elif text: at = chance.randrange(len(text)); text += text[at:at + chance.randrange(1000)]
        yield bytes(text)


def pack(kind, text, level=6, strategy=0, memory=8, flush=False):
    c = zlib.compressobj(level, 8, WINDOW[kind], memory, strategy)
    if not flush: return c.compress(text) + c.flush()
    half = len(text) // 2
    return c.compress(text[:half]) + c.flush(zlib.Z_SYNC_FLUSH) + c.compress(text[half:]) + c.flush(zlib.Z_FULL_FLUSH) + c.flush()


def gzip_with(flags, extra, packed):
    return packed[:3] + bytes([flags]) + packed[4:10] + extra + packed[10:]


cases = []          # name, kind, data, and what comes out: bytes, None if it has to be refused, or ... to ask zlib alone


def case(name, kind, data, want=...): cases.append((name, kind, bytes(data), want))


for text in texts():
    for kind in GZIP, ZLIB, BARE:
        for level in 0, 1, 6, 9: case(f'level {level}', kind, pack(kind, text, level), text)
        for strategy in 1, 2, 3, 4: case(f'strategy {strategy}', kind, pack(kind, text, 6, strategy, chance.choice([1, 8, 9])), text)
        case('flushed', kind, pack(kind, text, flush=True), text)

# What may stand around it
plain = b'a page about chess ' * 30
usual = pack(GZIP, plain)
case('name', GZIP, gzip_with(8, b'page.html\0', usual), plain)
case('everything', GZIP, gzip_with(0x1d, b'\5\0abcde' + b'name\0' + b'comment\0', usual), plain)
head = gzip_with(0x1e, b'\0\0' + b'\0' + b'\0', usual[:10])
case('checksum of the start', GZIP, head + struct.pack('<H', zlib.crc32(head) & 0xffff) + usual[10:], plain)
case('two files', GZIP, usual + pack(GZIP, b'and more'), plain + b'and more')
case('empty files', GZIP, pack(GZIP, b'') * 3 + usual, plain)
case('zeros behind it', GZIP, usual + bytes(50), plain)
case('text behind it', GZIP, usual + b'the end', plain)
case('one byte behind it', GZIP, usual + b'\x1f', plain)
case('half a second file', GZIP, usual + usual[:30], None)
case('no repeat from the first file', GZIP, usual + pack(GZIP, b'')[:10] + Bits().number(3, 3).repeat(5, 5).letter(256).bytes() + bytes(8), None)
case('more behind zlib', ZLIB, pack(ZLIB, plain) + b'more', plain)
case('nothing', GZIP, b'', None)
case('not gzip', GZIP, b'<html>this is a page</html>', None)
case('zlib as gzip', GZIP, pack(ZLIB, plain), None)
case('gzip as zlib', ZLIB, usual, None)
case('unknown flag', GZIP, gzip_with(0x20, b'', usual), None)
case('other packing', GZIP, usual[:2] + b'\7' + usual[3:], None)
case('wrong checksum', GZIP, usual[:-8] + bytes([usual[-8] ^ 1]) + usual[-7:], None)
case('wrong size', GZIP, usual[:-1] + b'\1', None)
z = pack(ZLIB, plain)
case('wrong checksum', ZLIB, z[:-1] + bytes([z[-1] ^ 1]), None)
d = zlib.compressobj(zdict=b'chess'); case('needs words', ZLIB, d.compress(plain) + d.flush(), None)
for i in range(len(usual)): case(f'cut after {i}', GZIP, usual[:i], None)
for i in range(len(z)): case(f'cut after {i}', ZLIB, z[:i], None)

# Written by hand
def fixed(): return Bits().number(3, 3)
case('unknown block', BARE, Bits().number(7, 3).bytes() + bytes(9), None)
case('size of a plain block', BARE, b'\1\5\0\xfb\xffhello', None)
case('plain block', BARE, b'\1\5\0\xfa\xffhello', b'hello')
case('empty plain blocks', BARE, b'\0\0\0\xff\xff' * 9 + b'\1\0\0\xff\xff', b'')
case('before the beginning', BARE, fixed().letter(97).repeat(3, 2).letter(256).bytes() + bytes(9), None)
case('from the beginning', BARE, fixed().letter(97).repeat(258, 1).letter(256).bytes() + bytes(9), b'a' * 259)
for n in 286, 287: case(f'length {n}', BARE, fixed().letter(97).letter(n).bytes() + bytes(9), None)
for n in 30, 31: case(f'distance {n}', BARE, fixed().letter(97).letter(257).code(n, 5).bytes() + bytes(9), None)
# 258 can also be written as 227 and 31 more, which zlib never does.
case('another 258', BARE, fixed().letter(97).letter(284).number(31, 5).code(0, 5).letter(256).bytes(), b'a' * 259)
for flip in range(60):
    bits, text = fixed(), bytearray()
    for _ in range(chance.choice([40, 400, 4000])):
        if not text or chance.randrange(3) == 0:
            bits.letter(n := chance.randrange(256)); text.append(n)
        else:
            length = chance.choice([3, 258, chance.randrange(3, 259)])
            distance = min(len(text), chance.choice([1, 2, 32768, 32767, chance.randrange(1, 32769)]))
            bits.repeat(length, distance)
            for _ in range(length): text.append(text[-distance])
    case('any repeats', BARE, bits.letter(256).bytes(), text)
# Lengths of codes that make sense or don't
def block(letters, distances, first=None): return Bits().number(5, 3).codes(letters, distances, first)
some = [0] * 257; some[256] = 1
case('only an end', BARE, block(some, [0]).code(0, 1).bytes(), b'')
case('a code that is none', BARE, block(some, [0]).code(1, 1).bytes() + bytes(9), None)
two = list(some); two[97] = 1
case('no distances', BARE, block(two, [0]).code(0, 1).code(0, 1).code(1, 1).bytes(), b'aa')
none = list(two); none[256] = 0
case('no end', BARE, block(none, [0]).bytes() + bytes(9), None)
three = two + [0]; three[97] = 2; three[257] = 2
case('one distance', BARE, block(three, [1]).code(2, 2).code(3, 2).code(0, 1).code(0, 1).bytes(), b'aaaa')
case('the other distance', BARE, block(three, [1]).code(2, 2).code(3, 2).code(1, 1).bytes() + bytes(9), None)
case('repeat without distances', BARE, block(three, [0]).code(2, 2).code(3, 2).bytes() + bytes(9), None)
case('distances with a gap', BARE, block(three, [2]).code(0, 1).bytes(), None)
gap = list(two); gap[97] = 2
case('letters with a gap', BARE, block(gap, [0]).bytes() + bytes(9), None)
many = list(two); many[98] = 1
case('too many codes', BARE, block(many, [0]).bytes() + bytes(9), None)
for n in 287, 288: case(f'{n} letters', BARE, block(two + [0] * (n - 257), [0]).code(0, 1).code(1, 1).bytes(), None)
for n in 31, 32: case(f'{n} distances', BARE, block(two, [0] * n).code(0, 1).code(1, 1).bytes(), None)
case('30 distances', BARE, block(two, [0] * 30).code(0, 1).code(1, 1).bytes(), b'a')
# Lengths as two bits for 0 or 1, and one bit for many zeros. At the end there is one zero, or more than there may be.
def zeros(bits, amount): return bits.code(0, 1).number(amount - 11, 7)
def short(): return zeros(zeros(zeros(Bits().number(5, 3).number(0, 10).number(14, 4).number(0, 6).number(1, 3).number(2, 3).number(0, 39)
    .number(2, 3), 97).code(3, 2), 138), 20).code(3, 2)
case('one zero', BARE, short().code(2, 2).code(0, 1).code(1, 1).bytes(), b'a')
case('too many zeros', BARE, zeros(short(), 11).code(0, 1).code(1, 1).bytes(), None)
long = [0] * 257
for i in range(15): long[i] = i + 1
long[256] = 15
codes = canonical(long)
bits = block(long, [0])
for i in range(15): bits.code(*codes[i])
case('codes of every length', BARE, bits.code(*codes[256]).bytes(), bytes(range(15)))
case('no first codes', BARE, Bits().number(5, 3).number(0, 14).number(0, 12).bytes() + bytes(9), None)
case('one first code', BARE, Bits().number(5, 3).number(0, 14).number(1, 12).bytes() + bytes(9), None)
case('repeats the length before the first', BARE, Bits().number(5, 3).number(0, 14).number(1, 3).number(1, 3).bytes() + bytes(9), None)

# The longest codes with the most bits behind them, and shorter ones between, so that every number of bits is left before one of them
far = chance.randbytes(32768)
long = [0] * 286
for i in range(14): long[i] = i + 1
long[256] = long[284] = 15
distances = list(range(1, 15)) + [0] * 14 + [15, 15]
codes, codes_far = canonical(long), canonical(distances)
bits, text = Bits(), bytearray(far)
bits.bits = Bits().number(0, 8).number(32768, 16).number(32767, 16).bits + [byte >> i & 1 for byte in far for i in range(8)]
bits.number(5, 3).codes(long, distances)
for _ in range(3000):
    if chance.randrange(2): n = chance.randrange(14); bits.code(*codes[n]); text.append(n)
    else:
        more, extra, which = chance.randrange(31), chance.randrange(8192), chance.choice([28, 29])
        bits.code(*codes[284]).number(more, 5).code(*codes_far[which]).number(extra, 13)
        for _ in range(227 + more): text.append(text[-DISTANCES[which][0] - extra])
case('the longest codes', BARE, bits.code(*codes[256]).bytes(), bytes(text))
# Right, apart from what the first two bytes of zlib say
for name, first in ('a window that is too large', 0x88), ('words without their number', 0x78):
    second = 0x20 if first == 0x78 else 0
    case(name, ZLIB, bytes([first, second + 31 - (first * 256 + second) % 31]) + z[2:], None)

# Damaged ones. zlib says what is left of them.
good = [c for c in cases if c[3] not in (None, ...) and 20 < len(c[2]) < 3000]
for i in range(6000):
    name, kind, data, _ = chance.choice(good)
    data = bytearray(data)
    for _ in range(chance.choice([1, 1, 2, 5])):
        at = chance.randrange(min(len(data), chance.choice([30, 200, 3000])))
        way = chance.randrange(4)
        if way < 2: data[at] ^= 1 << chance.randrange(8)
        elif way == 2: data[at] = chance.randrange(256)
        elif len(data) > 9: del data[at:at + chance.randrange(1, 4)]
    case('damaged ' + name, kind, data)
for i in range(2000): case('anything', BARE, bytes([chance.randrange(256) & ~2 | 4 if i % 2 else chance.randrange(256)]) + chance.randbytes(chance.randrange(300)))


program = subprocess.Popen([sys.argv[1]], stdin=subprocess.PIPE, stdout=subprocess.PIPE)


def send():
    for _, kind, data, _ in cases:
        seed = chance.getrandbits(60)
        if len(data) > 20000: seed |= 2          # one byte at a time would take too long
        program.stdin.write(struct.pack('<3Q', kind, seed, len(data)) + data)
    program.stdin.write(bytes(24)); program.stdin.close()


def number():
    data = program.stdout.read(8)
    if len(data) < 8: sys.exit(f'the program ended at {name!r}, {data_in[:60].hex()}')
    return struct.unpack('<Q', data)[0]


threading.Thread(target=send, daemon=True).start()
refused = damaged_right = 0
for name, kind, data_in, want in cases:
    out = bytearray()
    while size := number(): out += program.stdout.read(size)
    good, used = number(), number()
    theirs, all_there, why = by_zlib(kind, data_in)
    # We don't look at the checksum of the start.
    if why.endswith('header crc mismatch'): continue
    where = f'{name}, kind {kind}, {len(data_in)} bytes, {data_in[:400].hex()}: '
    if want is None: assert not all_there, where + 'zlib accepts this'
    elif want is not ...: assert all_there and theirs == want, where + 'the test itself is wrong ' + why
    assert good == all_there, where + f'we say {good}, and zlib {all_there} {why}'
    if name == 'no end': assert not out, where + 'it began without a code for the end'
    if good: assert out == theirs, where + 'something else came out'
    else:
        refused += 1
        # The last byte that zlib got can have 8 repeats in it.
        assert out.startswith(theirs) and len(out) <= len(theirs) + 8 * 258, where + f'{len(out)} bytes came out, and {len(theirs)} from zlib'
    if want is ... and good: damaged_right += 1
    if name == 'more behind zlib': assert used == len(data_in) - 4, where + 'it read what is behind the end'
assert program.wait() == 0
print(len(cases), 'cases,', refused, 'refused,', damaged_right, 'damaged ones still right')
