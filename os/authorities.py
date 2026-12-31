"""Makes authorities.pwny: the names and keys of everybody Mozilla trusts to sign certificates of web servers.

python3 os/authorities.py certdata.txt

The list is part of Firefox: https://raw.githubusercontent.com/mozilla-firefox/firefox/main/security/nss/lib/ckfw/builtins/certdata.txt
"""
import base64, calendar, sys, time, unicodedata
from pathlib import Path


def objects(text):
    """The list consists of objects, and each has lines with a name, a kind and a value."""
    found = {}
    lines = iter(text.splitlines())
    for line in lines:
        words = line.split(None, 2)
        if not words or line.startswith("#"):
            continue
        if words[0] == "CKA_CLASS" and found:
            yield found
            found = {}
        if len(words) > 1 and words[1] == "MULTILINE_OCTAL":
            octal = ""
            for line in lines:
                if line == "END":
                    break
                octal += line
            found[words[0]] = bytes(int(n, 8) for n in octal.split("\\")[1:])
        elif len(words) > 2:
            found[words[0]] = words[2]
    yield found


def inside(data, at):
    """Where the contents of a piece of DER begin and end."""
    size, at = data[at + 1], at + 2
    if size >= 0x80:
        more = size - 0x80
        size, at = int.from_bytes(data[at:at + more], "big"), at + more
    return at, at + size


def pieces(data):
    """The pieces of DER one after the other, each as a whole."""
    at, out = 0, []
    while at < len(data):
        _, end = inside(data, at)
        out.append(data[at:end])
        at = end
    return out


def contents(data):
    start, end = inside(data, 0)
    return data[start:end]


def main():
    everything = list(objects(Path(sys.argv[1]).read_text()))
    trusted = {(o["CKA_ISSUER"], o["CKA_SERIAL_NUMBER"]) for o in everything
               if o["CKA_CLASS"] in ("CKO_NSS_TRUST", "CKO_TRUST")
               and "CKT_NSS_TRUSTED_DELEGATOR" in o.get("CKA_TRUST_SERVER_AUTH", o.get("CKA_PKCS_TRUST_SERVER_AUTH", ""))}
    lines = []
    for o in everything:
        if o["CKA_CLASS"] != "CKO_CERTIFICATE" or (o["CKA_ISSUER"], o["CKA_SERIAL_NUMBER"]) not in trusted:
            continue
        body = pieces(contents(pieces(contents(o["CKA_VALUE"]))[0]))
        if body[0][0] == 0xa0:
            body = body[1:]
        subject, key = body[4], body[5]
        assert subject == o["CKA_SUBJECT"]
        after = o.get("CKA_NSS_SERVER_DISTRUST_AFTER")
        date = calendar.timegm(time.strptime(after.decode(), "%y%m%d%H%M%SZ")) if isinstance(after, bytes) else 0
        # Accents fall off, since the text screen doesn't have those letters.
        label = unicodedata.normalize("NFD", o["CKA_LABEL"].strip('"')).encode("ascii", "ignore").decode()
        assert label.isascii() and label.isprintable() and not set(label) & set('|"\\'), label
        lines.append((label, date, base64.b64encode(subject).decode(), base64.b64encode(key).decode()))
    assert len(lines) == len(trusted) and len(lines) > 80
    lines.sort(key=lambda line: line[0].lower())
    out = f"""// Everybody whom Mozilla trusts to sign certificates of web servers. Written by `authorities.py`, from the list in Firefox.
// This file is under the Mozilla Public License 2.0, as that list is: http://mozilla.org/MPL/2.0/
// Each has a name for people, a date, the name in certificates and the key, both as they are there (DER), in base64.
// Certificates made after the date don't count any more. 0 means that there is none.

book white rook AUTHORITIES = {len(lines)};

play authority_text(white rook number) -> queen<black pawn> {{
"""
    for i, line in enumerate(lines):
        out += f'    check (number == {i}) {{ checkmate "{"|".join(map(str, line))}"; }}\n'
    out += '    resign "there is no such authority";\n}\n'
    Path(__file__).with_name("authorities.pwny").write_text(out)
    print(f"{len(lines)} authorities, {len(out)} bytes")


main()
