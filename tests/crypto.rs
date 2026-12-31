//! The hashes, ciphers and signatures of PwnSlopSy, on Linux, compared with Python's. Needs `python3`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Builds a program from `tests/crypto`.
fn build(name: &str) -> PathBuf {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("crypto_{name}"));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/crypto/{name}.pwny"));
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    program
}

/// Runs a program from `tests/crypto`, and gives back what it printed.
fn run(name: &str) -> String {
    let out = Command::new(build(name)).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{text}{}", String::from_utf8_lossy(&out.stderr));
    text
}

/// The same with something to read.
fn run_with(name: &str, input: Vec<u8>) -> String {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("crypto_{name}_input"));
    std::fs::write(&file, input).unwrap();
    let out = Command::new(build(name)).stdin(std::fs::File::open(&file).unwrap()).output().unwrap();
    let got = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "after {}: {}", got.lines().count(), String::from_utf8_lossy(&out.stderr));
    got
}

/// The bytes that hexadecimal digits stand for
fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
}

fn python(code: &str) -> String {
    let out = Command::new("python3").args(["-c", code]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

fn same(got: &str, want: &str) {
    for (i, (got, want)) in got.lines().zip(want.lines()).enumerate() {
        assert_eq!(got, want, "line {}", i + 1);
    }
    assert_eq!(got.lines().count(), want.lines().count());
}

#[test]
fn hashes_and_dates() {
    let want = "
import hashlib, datetime
for i in range(301):
    for kind in 'sha256', 'sha384', 'sha512': print(hashlib.new(kind, bytes(j & 255 for j in range(i))).hexdigest())
for i in range(1880): print((datetime.datetime(1970, 1, 1) + datetime.timedelta(seconds=i * 97 * 86400 + 43200 + i)).strftime('%Y-%m-%d %H:%M:%S %A'))
";
    same(&run("hashes"), &python(want));
}

/// The published values are from RFC 4231 and RFC 5869, so a mistake that Python's side shares would show.
#[test]
fn keys() {
    let want = "
import hashlib, hmac
print('5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843')
print('af45d2e376484031617f78d2b58a6b1b9c7ef464f5a01b47e42ec3736322445e8e2240ca5e69e2c78b3239ecfab21649')
print('60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54')
print('4ece084485813e9088d2c63a041bc5b44f9ef1012a2b588f3cd11f05033ac4c60c2ef6ab4030fe8296248df163f44952')
print('077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5')
print('3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865')
print('19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04')
print('8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8')
data = bytes(i & 255 for i in range(400))
def expand(kind, key, use, size):
    out = part = b''
    for i in range(1, 256):
        part = hmac.new(key, part + use + bytes([i]), kind).digest()
        out += part
    return out[:size].hex()
for kind, size in ('sha256', 32), ('sha384', 48):
    for n in range(201): print(hmac.new(data[3:3 + n], data[7:7 + n * 7 % 301], kind).hexdigest())
    for n in range(151):
        key = hmac.new(data[5:5 + n], data[9:9 + n * 5 % 203], kind).digest()
        print(key.hex())
        print(expand(kind, key, data[1:1 + n * 3 % 101], n))
    print(expand(kind, data[:size], data[1:10], 255 * size))
    print('too much')
";
    same(&run("keys"), &python(want));
}

/// The published values are from RFC 8439 and from the authors of GCM. The rest is compared with OpenSSL, which Python brings along.
#[test]
fn seals() {
    let want = "
import ctypes, ctypes.util
lib = ctypes.CDLL(ctypes.util.find_library('crypto'))
pointer, number = ctypes.c_void_p, ctypes.c_int
for name in 'EVP_CIPHER_CTX_new', 'EVP_chacha20_poly1305', 'EVP_aes_128_gcm':
    getattr(lib, name).restype, getattr(lib, name).argtypes = pointer, []
lib.EVP_EncryptInit_ex.argtypes = [pointer, pointer, pointer, ctypes.c_char_p, ctypes.c_char_p]
lib.EVP_EncryptUpdate.argtypes = [pointer, pointer, ctypes.POINTER(number), ctypes.c_char_p, number]
lib.EVP_EncryptFinal_ex.argtypes = [pointer, pointer, ctypes.POINTER(number)]
lib.EVP_CIPHER_CTX_ctrl.argtypes = [pointer, number, number, pointer]
lib.EVP_CIPHER_CTX_free.argtypes = [pointer]
def seal(cipher, key, nonce, extra, text):
    c, size = lib.EVP_CIPHER_CTX_new(), number(0)
    out, tag = ctypes.create_string_buffer(len(text) + 16), ctypes.create_string_buffer(16)
    assert lib.EVP_EncryptInit_ex(c, cipher, None, key, nonce) == 1
    if extra: assert lib.EVP_EncryptUpdate(c, None, size, extra, len(extra)) == 1
    if text: assert lib.EVP_EncryptUpdate(c, out, size, text, len(text)) == 1
    assert lib.EVP_EncryptFinal_ex(c, ctypes.create_string_buffer(16), size) == 1
    assert lib.EVP_CIPHER_CTX_ctrl(c, 16, 16, tag) == 1
    lib.EVP_CIPHER_CTX_free(c)
    return (out.raw[:len(text)] + tag.raw).hex()
print('d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b61161ae10b594f09e26a7e902ecbd0600691')
print('42831ec2217774244b7221b784d0d49ce3aa212f2c02a4e035c17e2329aca12e21d514b25466931c7d8f6a5aac84aa051ba30b396a0aac973d58e0915bc94fbc3221a5db94fae95ae7121a47')
data, next = bytearray(), 1
for i in range(1200):
    next = next * 167 + 13 & 0xffff
    data.append(next >> 8)
data, ones = bytes(data), bytes([255]) * 1200
for cipher, size in (lib.EVP_chacha20_poly1305(), 32), (lib.EVP_aes_128_gcm(), 16):
    for n in range(201):
        print(seal(cipher, data[n:n + size], data[n + 32:n + 44], data[n + 44:n + 44 + n * 7 % 83], data[n + 50:n + 50 + n]))
    print(seal(cipher, ones[:size], ones[:12], ones[:64], ones[:1024]))
";
    same(&run("seals"), &python(want));
}

/// The published values are from RFC 7748, and OpenSSL works out the rest.
#[test]
fn secrets() {
    let want = "
import ctypes, ctypes.util
lib = ctypes.CDLL(ctypes.util.find_library('crypto'))
pointer, text, size = ctypes.c_void_p, ctypes.c_char_p, ctypes.c_size_t
X25519 = 1034
for name in 'EVP_PKEY_new_raw_private_key', 'EVP_PKEY_new_raw_public_key':
    getattr(lib, name).restype, getattr(lib, name).argtypes = pointer, [ctypes.c_int, pointer, text, size]
lib.EVP_PKEY_get_raw_public_key.argtypes = [pointer, text, ctypes.POINTER(size)]
lib.EVP_PKEY_CTX_new.restype, lib.EVP_PKEY_CTX_new.argtypes = pointer, [pointer, pointer]
lib.EVP_PKEY_derive_init.argtypes = [pointer]
lib.EVP_PKEY_derive_set_peer.argtypes = [pointer, pointer]
lib.EVP_PKEY_derive.argtypes = [pointer, text, ctypes.POINTER(size)]
def point(secret):
    out, n = ctypes.create_string_buffer(32), size(32)
    assert lib.EVP_PKEY_get_raw_public_key(lib.EVP_PKEY_new_raw_private_key(X25519, None, secret, 32), out, n) == 1
    return out.raw
def shared(secret, other):
    c = lib.EVP_PKEY_CTX_new(lib.EVP_PKEY_new_raw_private_key(X25519, None, secret, 32), None)
    out, n = ctypes.create_string_buffer(32), size(32)
    assert lib.EVP_PKEY_derive_init(c) == 1
    good = lib.EVP_PKEY_derive_set_peer(c, lib.EVP_PKEY_new_raw_public_key(X25519, None, other, 32)) == 1
    return out.raw.hex() if good and lib.EVP_PKEY_derive(c, out, n) == 1 else 'refused'
print('c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552')
print('95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957')
print('422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079')
print('684cf59ba83309552800ef566f2f4d3c1c3887c49360e3875f2eb94d99532c51')
data, next = bytearray(), 1
for i in range(3300):
    next = next * 167 + 13 & 0xffff
    data.append(next >> 8)
data = bytes(data)
for i in range(0, 3200, 32):
    secret = data[i:i + 32]
    print(point(secret).hex())
    print(shared(secret, point(data[i + 32:i + 64])))
for high in 0, 1 << 255:
    for n in [*range(20), *range(2**255 - 20, 2**255)]: print(shared(secret, (n | high).to_bytes(32, 'little')))
print('refused')
print('refused')
nine = (9).to_bytes(32, 'little')
print(shared(bytes(32), nine))
print(shared(bytes([255]) * 32, nine))
print(shared(bytes([255]) * 32, bytes([0xaa]) * 32))
";
    same(&run("secrets"), &python(want));
}

/// `signatures.py` says for each signature if it is right. Hundreds of them are forged in some way.
#[test]
fn signatures() {
    let cases = python(concat!(include_str!("crypto/openssl.py"), include_str!("crypto/signatures.py")));
    let got = run_with("signatures", cases.lines().flat_map(|line| bytes(line.rsplit(' ').next().unwrap())).collect());
    let wrong: Vec<&str> = (cases.lines().zip(got.lines()))
        .filter(|(case, got)| case.split(' ').next().unwrap() != *got)
        .map(|(case, _)| case.rsplit_once(' ').unwrap().0)
        .collect();
    assert!(wrong.is_empty(), "{} of {}: {wrong:#?}", wrong.len(), cases.lines().count());
    assert_eq!(got.lines().count(), cases.lines().count());
    assert!(cases.lines().filter(|case| case.starts_with("right")).count() > 150);
}

/// `certificates.py` says for each chain what is wrong with it. Some are those of real web servers, from 2026-12-31.
#[test]
fn certificates() {
    let real = concat!("REAL = '''", include_str!("crypto/real_chains.txt"), "'''\n");
    let cases = python(&[include_str!("crypto/openssl.py"), include_str!("crypto/authority.py"), real, include_str!("crypto/certificates.py")].concat());
    let cases: Vec<Vec<&str>> = cases.lines().map(|line| line.splitn(3, ' ').collect()).collect();
    let input = cases.iter().flat_map(|case| bytes(case[1])).collect();
    let got = run_with("certificates", input);
    let wrong: Vec<String> = (cases.iter().zip(got.lines()))
        .filter(|(case, got)| !(case[2] == *got || case[2] == "?" || case[2] == "*" && *got != "right"))
        .map(|(case, got)| format!("{}: {got}, not {}", case[0], case[2]))
        .collect();
    assert!(wrong.is_empty(), "{} of {}: {wrong:#?}", wrong.len(), cases.len());
    assert_eq!(got.lines().count(), cases.len());
}

/// The connection that is published in RFC 8448, byte for byte. OpenSSL and our own server could share a mistake with us, but not this.
#[test]
fn published_connection() {
    let value = |name: &str| {
        let line = include_str!("crypto/rfc8448.txt").lines().find(|line| line.split(' ').next() == Some(name));
        line.unwrap_or_else(|| panic!("no {name}")).split(' ').nth(1).unwrap()
    };
    let input = ["private", "hello", "server_hello", "server_change", "server_record", "server_end"].iter().flat_map(|name| {
        let part = bytes(value(name));
        [(part.len() as u16).to_be_bytes().to_vec(), part].concat()
    });
    let got = run_with("trace", input.collect());
    // Its server says how long our records may be, which we never asked about. And its certificate has no name of a server in it.
    let want = [
        value("public"),
        value("client_greeting_secret"),
        value("server_greeting_secret"),
        value("master_secret"),
        "the server sent something that nobody asked for",
        value("server_messages"),
        "it's for another name",
        value("client_finished"),
        value("client_data_secret"),
        value("server_data_secret"),
        value("client_end"),
    ];
    same(&got, &want.join("\n"));
}

/// The greeting of TLS 1.3 and everything after it, with OpenSSL, and with a server that does things wrong on purpose
#[test]
fn tls() {
    let program = format!("PROGRAM = {:?}\n", build("tls"));
    let parts = [include_str!("crypto/openssl.py"), include_str!("crypto/authority.py"), &program, include_str!("crypto/tls.py")];
    let got = python(&parts.concat());
    assert_eq!(got, "540 cases\n");
}
