"""Makes certificates for the other scripts here. Comes after `openssl.py`."""
import base64, calendar, time

spki = function('i2d_PUBKEY', ctypes.c_int, P, ctypes.POINTER(P))


def at(text):
    return calendar.timegm(time.strptime(text, '%Y-%m-%d'))


NOW = at('2027-06-15')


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


def pem(kind, data):
    return f'-----BEGIN {kind}-----\n{base64.encodebytes(data).decode()}-----END {kind}-----\n'


to_pkcs8 = function('EVP_PKEY2PKCS8', P, P)
pkcs8 = function('i2d_PKCS8_PRIV_KEY_INFO', ctypes.c_int, P, ctypes.POINTER(P))


def private(key):
    place = P()
    n = pkcs8(to_pkcs8(key.key), ctypes.byref(place))
    return ctypes.string_at(place, n)


