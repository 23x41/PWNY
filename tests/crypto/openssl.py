"""Keys and signatures from OpenSSL, for the other scripts here. Python brings it along. `crypto.rs` puts this in front of them."""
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


def raw(n, size=None):
    return n.to_bytes(size or max(1, (n.bit_length() + 7) // 8), 'big')


def flipped(data, bit):
    out = bytearray(data)
    out[bit // 8] ^= 1 << bit % 8
    return bytes(out)


def der(tag, inside):
    n = len(inside)
    return bytes([tag]) + (bytes([n]) if n < 128 else bytes([0x80 + len(raw(n))]) + raw(n)) + inside


def der_number(n):
    b = raw(n)
    return der(2, b'\0' + b if b[0] > 127 else b)


