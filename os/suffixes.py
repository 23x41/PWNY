"""Makes suffixes.pwny: the ends of names under which everybody can have a name of their own, such as `com` and `co.uk`.

python3 os/suffixes.py public_suffix_list.dat

The list is at https://publicsuffix.org/list/public_suffix_list.dat, and in the package `publicsuffix` of Debian.
"""
import sys
from pathlib import Path

RULE, BELOW, EXCEPT = 1, 2, 4


def main():
    ends = {}
    text = Path(sys.argv[1]).read_text(encoding="utf-8")
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("//"):
            continue
        rule = line.split()[0]
        what = RULE
        if rule.startswith("!"):
            rule, what = rule[1:], EXCEPT
        elif rule.startswith("*."):
            rule, what = rule[2:], BELOW
        assert "*" not in rule, line
        # Our addresses only have plain letters, so others are written as in the network: `xn--...`
        name = ".".join(part.encode("idna").decode() if not part.isascii() else part for part in rule.lower().split("."))
        assert set(name) <= set("abcdefghijklmnopqrstuvwxyz0123456789-."), name
        ends[name] = ends.get(name, 0) | what
    assert len(ends) > 8000
    version = next((line.split(":", 1)[1].strip() for line in text.splitlines() if line.startswith("// VERSION:")), "unknown")
    # Sorted by what stands in the file, which the search needs. `~` comes behind all letters.
    lines = sorted(f"{name}~{what}" for name, what in ends.items())
    packed = "".join(line + "|" for line in lines)
    out = f"""// The public suffix list: under these names, everybody can have a name of their own. Written by `suffixes.py`. Version: {version}
// This file is under the Mozilla Public License 2.0, as that list is: http://mozilla.org/MPL/2.0/
// Each name ends with `~` and a number: 1 if it is such an end itself, 2 if everything right below it is, 4 if it isn't although the one above says so,
// or a sum of these. They are sorted, and a `|` is behind each.

book white rook SUFFIX_BYTES = {len(packed)};
book queen<black pawn> SUFFIXES = "{packed}";
"""
    Path(__file__).with_name("suffixes.pwny").write_text(out)
    print(f"{len(ends)} names, {len(out)} bytes")


main()
