#!/usr/bin/env python3
"""Writes os/html_names.pwny: the names of HTML's elements, what is special about them, and the names of characters such as `&eacute;`.

    python3 os/html_names.py

The characters are in Python's own library. The result is part of the project, so this only has to run again after a change here.
"""
from html.entities import html5
from pathlib import Path

# What the standard (https://html.spec.whatwg.org/multipage/parsing.html) treats in the same way.
KINDS = {
    "SPECIAL": """address applet area article aside base basefont bgsound blockquote body br button caption center col colgroup dd details
        dir div dl dt embed fieldset figcaption figure footer form frame frameset h1 h2 h3 h4 h5 h6 head header hgroup hr html iframe img input
        keygen li link listing main marquee menu meta nav noembed noframes noscript object ol p param plaintext pre script search section
        select source style summary table tbody td template textarea tfoot th thead title tr track ul wbr xmp""",
    "SCOPE": "applet caption html table td th marquee object select template",
    "IMPLIED_END": "dd dt li optgroup option p rb rp rt rtc",
    "IMPLIED_TABLE_END": "caption colgroup dd dt li optgroup option p rb rp rt rtc tbody td tfoot th thead tr",
    "BLOCK": """address article aside blockquote center details dialog dir div dl fieldset figcaption figure footer header hgroup main menu
        nav ol p search section summary ul""",
    "BLOCK_END": """address article aside blockquote button center details dialog dir div dl fieldset figcaption figure footer header hgroup
        listing main menu nav ol pre search section select summary ul""",
    "HEADING": "h1 h2 h3 h4 h5 h6",
    "FORMATTING": "a b big code em font i nobr s small strike strong tt u",
    "IN_HEAD": "base basefont bgsound link meta noframes script style template title",
    "TABLE_PART": "caption col colgroup tbody td tfoot th thead tr",
    "TABLE_ROWS": "tbody tfoot thead",
    "NEVER_FOREIGN": """b big blockquote body br center code dd div dl dt em embed h1 h2 h3 h4 h5 h6 head hr i img li listing menu meta nobr ol
        p pre ruby s small span strong strike sub sup table tt u ul var""",
}
OTHERS = """abbr acronym audio bdi bdo canvas cite data datalist del dfn image ins kbd label legend map mark math meter optgroup output picture
    progress q samp slot svg time video annotation-xml desc foreignobject malignmark mglyph mi mn mo ms mtext"""

names = sorted(set(" ".join(KINDS.values()).split()) | set(OTHERS.split()))
assert len(names) < 255


def rows(items, width=150, indent="    "):
    line = indent
    for item in items:
        if len(line) + len(item) + 2 > width:
            yield line.rstrip()
            line = indent
        line += item + ", "
    yield line.rstrip()


def text(name, comment, pieces):
    """One long string, and where each piece of it begins. Ends with the place behind the last one."""
    places, at = [], 0
    for piece in pieces:
        places.append(at)
        at += len(piece.replace("\\0", "0"))
    places.append(at)
    assert at < 65536
    yield f"// {comment}"
    yield f'book queen<black pawn> {name} = "{"".join(pieces)}";'
    yield f"book black knight[{len(places)}] {name}_AT = ["
    yield from rows(map(str, places))
    yield "];"


out = ["// The names of HTML's elements, and of characters. Written by os/html_names.py, so change that instead.", ""]
out.append("// What an element is, as bits in TAG_KINDS")
for bit, kind in enumerate(KINDS):
    out.append(f"book black bishop {kind}_TAG = {1 << bit};")
out += ["", "// 0 is any other name."]
for number, name in enumerate(names, 1):
    out.append(f"book black bishop TAG_{name.upper().replace('-', '_')} = {number};")
out += ["", f"book white rook TAGS = {len(names)};"]
out += text("TAG_NAMES", "In the order of the alphabet, each with a 0 behind it", [name + "\\0" for name in names])
out.append(f"book black bishop[{len(names) + 1}] TAG_KINDS = [")
sets = [set(tags.split()) for tags in KINDS.values()]
out += rows(["0"] + [str(sum(1 << bit for bit, tags in enumerate(sets) if name in tags)) for name in names])
out += ["];", ""]

signs = sorted(html5.items())
out.append(f"book white rook SIGN_NAMES_COUNT = {len(signs)};")
out += text("SIGN_NAMES", "What follows a `&`. Some also work without the `;`, and are in here twice.", [name for name, _ in signs])
out.append("// The characters for them: 21 bits for the last one, and above them the one before, if there are two.")
out.append(f"book black rook[{len(signs)}] SIGNS_FOR_NAMES = [")
assert all(len(value) < 3 for _, value in signs)
out += rows([str(ord(v[-1]) | (ord(v[0]) << 21 if len(v) == 2 else 0)) for _, v in signs])
out.append("];")
Path(__file__).with_name("html_names.pwny").write_text("\n".join(out) + "\n")
