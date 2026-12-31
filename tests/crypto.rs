//! The hashes, ciphers and signatures of PwnSlopSy, on Linux, compared with Python's. Needs `python3`.

use std::path::Path;
use std::process::Command;

/// Runs a program from `tests/crypto`, and gives back what it printed.
fn run(name: &str) -> String {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("crypto_{name}"));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/crypto/{name}.pwny"));
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = Command::new(&program).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{text}{}", String::from_utf8_lossy(&out.stderr));
    text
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
    for kind in 'sha256', 'sha384': print(hashlib.new(kind, bytes(j & 255 for j in range(i))).hexdigest())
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
