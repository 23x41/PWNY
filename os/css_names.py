#!/usr/bin/env python3
"""Writes os/css_names.pwny: the properties of CSS that PwnSlopSy knows, their words, the names of colors, and the style sheet of the browser itself (os/standard.css).

    python3 os/css_names.py

The result is part of the project, so this only has to run again after a change here or in standard.css.
"""
import math
import re
from pathlib import Path

# What a property can be. `+`: nothing below 0. `inherits`: an element without it has that of its parent. `bare` and `hashless`: old pages may leave
# out the `px` or the `#`. `own`: css_values.pwny has a function for it. All other words are possible values.
KINDS = ["inherits", "length", "percent", "number", "whole", "color", "+", "bare", "hashless", "own"]

SIZE = "length percent + bare own auto min-content max-content fit-content stretch"
MOST = SIZE.replace("auto", "none")
PLACES = "normal stretch center start end flex-start flex-end"
SPREAD = PLACES + " space-between space-around space-evenly"
LINES = "none hidden dotted dashed solid double groove ridge inset outset"

# Those that others need come first: an `em` is the size of the letters. `-pwny-` is for the two halves of `background-size`, which have no names of their own.
LONG = """
font-family          | 0 | inherits own
font-size            | medium | inherits length percent + bare xx-small x-small small medium large x-large xx-large xxx-large larger smaller
font-weight          | 400 | inherits own normal bold bolder lighter
font-style           | normal | inherits own normal italic oblique
line-height          | normal | inherits length percent number + normal
color                | canvastext | inherits color hashless
direction            | ltr | inherits ltr rtl
text-align           | start | inherits start end left right center justify match-parent -webkit-center -webkit-left -webkit-right
text-indent          | 0px | inherits length percent bare
text-transform       | none | inherits none capitalize uppercase lowercase
white-space          | normal | inherits normal pre nowrap pre-wrap pre-line break-spaces
letter-spacing       | 0px | inherits length percent bare normal
word-spacing         | 0px | inherits length percent bare normal
overflow-wrap        | normal | inherits normal break-word anywhere
word-break           | normal | inherits normal break-all keep-all break-word
tab-size             | 8 | inherits length number +
list-style-type      | disc | inherits own none disc circle square decimal decimal-leading-zero lower-roman upper-roman lower-alpha upper-alpha lower-latin upper-latin lower-greek disclosure-open disclosure-closed
list-style-position  | outside | inherits outside inside
visibility           | visible | inherits visible hidden collapse
border-collapse      | separate | inherits separate collapse
-webkit-border-horizontal-spacing | 0px | inherits length + bare
-webkit-border-vertical-spacing   | 0px | inherits length + bare
caption-side         | top | inherits top bottom
display              | inline | own none contents inline block inline-block flow-root list-item flex inline-flex table inline-table table-row-group table-header-group table-footer-group table-row table-cell table-column table-column-group table-caption
position             | static | static relative absolute fixed sticky
float                | none | none left right inline-start inline-end
clear                | none | none left right both inline-start inline-end
box-sizing           | content-box | content-box border-box
width                | auto | SIZE
height               | auto | SIZE
min-width            | auto | SIZE
min-height           | auto | SIZE
max-width            | none | MOST
max-height           | none | MOST
top                  | auto | length percent bare auto
right                | auto | length percent bare auto
bottom               | auto | length percent bare auto
left                 | auto | length percent bare auto
margin-top           | 0px | length percent bare auto
margin-right         | 0px | length percent bare auto
margin-bottom        | 0px | length percent bare auto
margin-left          | 0px | length percent bare auto
padding-top          | 0px | length percent + bare
padding-right        | 0px | length percent + bare
padding-bottom       | 0px | length percent + bare
padding-left         | 0px | length percent + bare
border-top-style     | none | LINES
border-right-style   | none | LINES
border-bottom-style  | none | LINES
border-left-style    | none | LINES
border-top-width     | medium | length + bare thin medium thick
border-right-width   | medium | length + bare thin medium thick
border-bottom-width  | medium | length + bare thin medium thick
border-left-width    | medium | length + bare thin medium thick
border-top-color     | currentcolor | color hashless
border-right-color   | currentcolor | color hashless
border-bottom-color  | currentcolor | color hashless
border-left-color    | currentcolor | color hashless
border-top-left-radius     | 0px | length percent + own
border-top-right-radius    | 0px | length percent + own
border-bottom-right-radius | 0px | length percent + own
border-bottom-left-radius  | 0px | length percent + own
background-color     | transparent | color hashless
background-image     | none | own none
background-repeat    | repeat | own repeat no-repeat repeat-x repeat-y space round
background-position-x | 0% | length percent own left center right
background-position-y | 0% | length percent own top center bottom
vertical-align       | baseline | length percent bare baseline sub super top text-top middle bottom text-bottom -webkit-baseline-middle
text-decoration-line | none | own
text-decoration-style | solid | solid double dotted dashed wavy
text-decoration-color | currentcolor | color
text-overflow        | clip | clip ellipsis
overflow-x           | visible | visible hidden clip scroll auto
overflow-y           | visible | visible hidden clip scroll auto
opacity              | 1 | number percent
z-index              | auto | whole auto
table-layout         | auto | auto fixed
content              | normal | own normal none
flex-direction       | row | row row-reverse column column-reverse
flex-wrap            | nowrap | nowrap wrap wrap-reverse
flex-grow            | 0 | number +
flex-shrink          | 1 | number +
flex-basis           | auto | length percent + own auto content min-content max-content fit-content stretch
order                | 0 | whole
justify-content      | normal | own SPREAD left right
align-content        | normal | own SPREAD baseline last-baseline
align-items          | normal | own PLACES self-start self-end baseline last-baseline
align-self           | auto | own auto PLACES self-start self-end baseline last-baseline
row-gap              | normal | length percent + normal
column-gap           | normal | length percent + normal
appearance           | none | none auto button checkbox listbox menulist menulist-button meter progress-bar radio searchfield textarea textfield
mask-image           | none | own none
object-fit           | fill | fill contain cover none scale-down
-pwny-background-width  | auto | length percent + own auto cover contain
-pwny-background-height | auto | length percent + own auto
"""

# Several properties in one. Those that take one to four values for the sides come first, and then those with a value for both of two properties.
def sides(pattern): return " ".join(pattern.replace("*", side) for side in ("top", "right", "bottom", "left"))


SHORT = {
    "margin": sides("margin-*"), "padding": sides("padding-*"), "inset": "top right bottom left", "border-width": sides("border-*-width"),
    "border-style": sides("border-*-style"), "border-color": sides("border-*-color"),
    "margin-inline": "margin-left margin-right", "margin-block": "margin-top margin-bottom", "padding-inline": "padding-left padding-right",
    "padding-block": "padding-top padding-bottom", "inset-inline": "left right", "inset-block": "top bottom",
    "border-inline-width": "border-left-width border-right-width", "border-block-width": "border-top-width border-bottom-width",
    "border-inline-style": "border-left-style border-right-style", "border-block-style": "border-top-style border-bottom-style",
    "border-inline-color": "border-left-color border-right-color", "border-block-color": "border-top-color border-bottom-color",
    "overflow": "overflow-x overflow-y", "gap": "row-gap column-gap", "border-spacing": "-webkit-border-horizontal-spacing -webkit-border-vertical-spacing",
    "place-content": "align-content justify-content",
    "border": " ".join(sides(f"border-*-{what}") for what in ("width", "style", "color")),
    "border-top": "border-top-width border-top-style border-top-color", "border-right": "border-right-width border-right-style border-right-color",
    "border-bottom": "border-bottom-width border-bottom-style border-bottom-color", "border-left": "border-left-width border-left-style border-left-color",
    "border-inline": "border-left-width border-right-width border-left-style border-right-style border-left-color border-right-color",
    "border-block": "border-top-width border-bottom-width border-top-style border-bottom-style border-top-color border-bottom-color",
    "border-radius": "border-top-left-radius border-top-right-radius border-bottom-right-radius border-bottom-left-radius",
    "background": "background-color background-image background-repeat background-position-x background-position-y -pwny-background-width -pwny-background-height",
    "background-size": "-pwny-background-width -pwny-background-height",
    "background-position": "background-position-x background-position-y",
    "font": "font-family font-size font-weight font-style line-height",
    "list-style": "list-style-type list-style-position",
    "text-decoration": "text-decoration-line text-decoration-style text-decoration-color",
    "flex": "flex-grow flex-shrink flex-basis", "flex-flow": "flex-direction flex-wrap",
    "text-wrap": "white-space",
}

# With `-webkit-background-size`, one number is meant for both sides in Chromium, and here only for the width.
# Other names for the same. Text only goes from left to right, and from top to bottom.
ALIASES = {"word-wrap": "overflow-wrap", "mask": "mask-image", "-webkit-mask": "mask-image", "-webkit-mask-image": "mask-image", "-webkit-background-size": "background-size", "-webkit-appearance": "appearance", "grid-gap": "gap", "grid-row-gap": "row-gap", "grid-column-gap": "column-gap",
           "inline-size": "width", "block-size": "height", "min-inline-size": "min-width", "min-block-size": "min-height",
           "max-inline-size": "max-width", "max-block-size": "max-height",
           "border-start-start-radius": "border-top-left-radius", "border-start-end-radius": "border-top-right-radius",
           "border-end-end-radius": "border-bottom-right-radius", "border-end-start-radius": "border-bottom-left-radius"}
for logical, side in (("inline-start", "left"), ("inline-end", "right"), ("block-start", "top"), ("block-end", "bottom")):
    for name in ("margin-*", "padding-*", "border-*", "border-*-width", "border-*-style", "border-*-color"): ALIASES[name.replace("*", logical)] = name.replace("*", side)
    ALIASES["inset-" + logical] = side
for name in """box-sizing border-radius flex flex-direction flex-wrap flex-flow flex-grow flex-shrink flex-basis order justify-content align-items align-self
        align-content border-top-left-radius border-top-right-radius border-bottom-left-radius border-bottom-right-radius""".split(): ALIASES["-webkit-" + name] = name
for logical, side in (("margin-start", "margin-left"), ("margin-end", "margin-right"), ("padding-start", "padding-left"), ("padding-end", "padding-right")):
    ALIASES["-webkit-" + logical] = side

COLORS = """
    aliceblue f0f8ff antiquewhite faebd7 aqua 00ffff aquamarine 7fffd4 azure f0ffff beige f5f5dc bisque ffe4c4 black 000000 blanchedalmond ffebcd blue 0000ff
    blueviolet 8a2be2 brown a52a2a burlywood deb887 cadetblue 5f9ea0 chartreuse 7fff00 chocolate d2691e coral ff7f50 cornflowerblue 6495ed cornsilk fff8dc crimson
    dc143c cyan 00ffff darkblue 00008b darkcyan 008b8b darkgoldenrod b8860b darkgray a9a9a9 darkgreen 006400 darkgrey a9a9a9 darkkhaki bdb76b darkmagenta 8b008b
    darkolivegreen 556b2f darkorange ff8c00 darkorchid 9932cc darkred 8b0000 darksalmon e9967a darkseagreen 8fbc8f darkslateblue 483d8b darkslategray 2f4f4f
    darkslategrey 2f4f4f darkturquoise 00ced1 darkviolet 9400d3 deeppink ff1493 deepskyblue 00bfff dimgray 696969 dimgrey 696969 dodgerblue 1e90ff firebrick b22222
    floralwhite fffaf0 forestgreen 228b22 fuchsia ff00ff gainsboro dcdcdc ghostwhite f8f8ff gold ffd700 goldenrod daa520 gray 808080 green 008000 greenyellow adff2f
    grey 808080 honeydew f0fff0 hotpink ff69b4 indianred cd5c5c indigo 4b0082 ivory fffff0 khaki f0e68c lavender e6e6fa lavenderblush fff0f5 lawngreen 7cfc00
    lemonchiffon fffacd lightblue add8e6 lightcoral f08080 lightcyan e0ffff lightgoldenrodyellow fafad2 lightgray d3d3d3 lightgreen 90ee90 lightgrey d3d3d3 lightpink
    ffb6c1 lightsalmon ffa07a lightseagreen 20b2aa lightskyblue 87cefa lightslategray 778899 lightslategrey 778899 lightsteelblue b0c4de lightyellow ffffe0 lime
    00ff00 limegreen 32cd32 linen faf0e6 magenta ff00ff maroon 800000 mediumaquamarine 66cdaa mediumblue 0000cd mediumorchid ba55d3 mediumpurple 9370db
    mediumseagreen 3cb371 mediumslateblue 7b68ee mediumspringgreen 00fa9a mediumturquoise 48d1cc mediumvioletred c71585 midnightblue 191970 mintcream f5fffa
    mistyrose ffe4e1 moccasin ffe4b5 navajowhite ffdead navy 000080 oldlace fdf5e6 olive 808000 olivedrab 6b8e23 orange ffa500 orangered ff4500 orchid da70d6
    palegoldenrod eee8aa palegreen 98fb98 paleturquoise afeeee palevioletred db7093 papayawhip ffefd5 peachpuff ffdab9 peru cd853f pink ffc0cb plum dda0dd powderblue
    b0e0e6 purple 800080 rebeccapurple 663399 red ff0000 rosybrown bc8f8f royalblue 4169e1 saddlebrown 8b4513 salmon fa8072 sandybrown f4a460 seagreen 2e8b57
    seashell fff5ee sienna a0522d silver c0c0c0 skyblue 87ceeb slateblue 6a5acd slategray 708090 slategrey 708090 snow fffafa springgreen 00ff7f steelblue 4682b4 tan
    d2b48c teal 008080 thistle d8bfd8 tomato ff6347 turquoise 40e0d0 violet ee82ee wheat f5deb3 white ffffff whitesmoke f5f5f5 yellow ffff00 yellowgreen 9acd32
    transparent 00000000"""

# What the system itself uses, as Chromium on Linux has it
SYSTEM = {"canvas": "ffffff", "canvastext": "000000", "linktext": "0000ee", "visitedtext": "551a8b", "activetext": "ff0000", "-webkit-link": "0000ee",
          "buttonface": "efefef", "buttontext": "000000", "buttonborder": "000000", "field": "ffffff", "fieldtext": "000000", "highlight": "1e90ff", "highlighttext": "ffffff",
          "mark": "ffff00", "marktext": "000000", "graytext": "808080"}


longs = []
for line in LONG.strip().split("\n"):
    name, first, kinds = (part.strip() for part in line.split("|"))
    for short, full in (("SIZE", SIZE), ("MOST", MOST), ("PLACES", PLACES), ("SPREAD", SPREAD), ("LINES", LINES)): kinds = re.sub(rf"\b{short}\b", full, kinds)
    longs.append((name, first, kinds.split()))
long_names = [name for name, _, _ in longs]
words = sorted({word for _, _, kinds in longs for word in kinds if word not in KINDS})
colors = COLORS.split()
colors = {name: value for name, value in zip(colors[::2], colors[1::2])}
assert len(colors) == 149
colors |= SYSTEM
assert len(long_names) + len(SHORT) < 255 and len(words) < 255 and all(len(name) < 48 for name in words + list(colors) + long_names + list(ALIASES))


def constant(name): return re.sub("[^A-Z]", "_", name.strip("-").upper())


def rows(items, width=150, indent="    "):
    line = indent
    for item in items:
        if len(line) + len(item) + 2 > width:
            yield line.rstrip()
            line = indent
        line += item + ", "
    yield line.rstrip()


def table(name, kind, items):
    items = list(items)
    yield f"book {kind}[{len(items)}] {name} = ["
    yield from rows(map(str, items))
    yield "];"


def text(name, comment, pieces):
    """One long string, and where each piece of it begins. Ends with the place behind the last one."""
    places = [0]
    for piece in pieces: places.append(places[-1] + len(piece) + 1)
    yield f"// {comment}"
    yield f'book queen<black pawn> {name} = "{"".join(piece + chr(92) + "0" for piece in pieces)}";'
    yield from table(name + "_AT", "black knight", places)


def color(value): return int((value + "ff")[:8], 16)


def first_value(name, text):
    """The value of a property that nobody has set, in the way of css_values.pwny."""
    kind = dict(word=1, number=2, whole=3, length=4, percent=5, color=6)
    if name in ("font-family", "text-decoration-line"): return kind["whole"] << 56
    if text in words: return kind["word"] << 56 | words.index(text) + 1
    if text == "currentcolor": return kind["color"] << 56 | 1 << 48
    if text in colors: return kind["color"] << 56 | color(colors[text])
    number, unit = re.fullmatch(r"(\d+)(px|%|)", text).groups()
    if name in ("z-index", "order"): return kind["whole"] << 56 | int(number)
    return kind[{"px": "length", "%": "percent", "": "number"}[unit]] << 56 | int(number) * 1000000


out = ["// The properties and words of CSS, colors, and the browser's own style sheet. Written by os/css_names.py, so change that instead.", ""]
out.append("// What a property can be, as bits in PROPERTY_KINDS")
for bit, kind in enumerate(KINDS): out.append(f"book black bishop TAKES_{dict([('+', 'NOTHING_BELOW')]).get(kind, constant(kind))} = {1 << bit};")
out += ["", "// Properties with one value"]
for number, name in enumerate(long_names): out.append(f"book white rook CSS_{constant(name)} = {number};")
out += ["", f"book white rook PROPERTIES = {len(long_names)};", "// And those that set several"]
for number, name in enumerate(SHORT, len(long_names)): out.append(f"book white rook CSS_{constant(name)} = {number};")
out += [f"book white rook CSS_ALL = {len(long_names) + len(SHORT)};"]
ids = {name: number for number, name in enumerate(long_names + list(SHORT) + ["all"])}
ids |= {alias: ids[name] for alias, name in ALIASES.items()}
known = sorted(ids)
out += ["", f"book white rook PROPERTY_NAMES_COUNT = {len(known)};"]
out += text("PROPERTY_NAMES", "In the order of the alphabet, each with a 0 behind it", known)
out += table("PROPERTY_NUMBERS", "black pawn", (ids[name] for name in known))
out += ["// The name of each, by its number"]
out += table("PROPERTY_PLACES", "black pawn", (known.index(name) for name in long_names))
out += table("PROPERTY_KINDS", "black bishop", (sum(1 << bit for bit, kind in enumerate(KINDS) if kind in kinds) for _, _, kinds in longs))
out += ["// What a property is that nobody has set"]
out += table("FIRST_VALUES", "black rook", (first_value(name, first) for name, first, _ in longs))
parts = [[ids[name] for name in names.split()] for names in SHORT.values()]
out += ["// Which ones a property for several sets"]
out += table("SHORT_PARTS", "black pawn", sum(parts, []))
out += table("SHORT_PARTS_AT", "black knight", [sum(len(p) for p in parts[:i]) for i in range(len(parts) + 1)])

out += ["", "// 0 is any other word."]
for number, name in enumerate(words, 1): out.append(f"book black rook WORD_{constant(name)} = {number};")
out.append(f"book white rook CSS_WORDS = {len(words)};")
out += text("CSS_WORD_NAMES", "In the order of the alphabet", words)
word_lists = [[words.index(word) + 1 for word in kinds if word not in KINDS] for _, _, kinds in longs]
out += ["// The words that each property takes"]
out += table("PROPERTY_WORDS", "black pawn", sum(word_lists, []))
out += table("PROPERTY_WORDS_AT", "black knight", [sum(len(p) for p in word_lists[:i]) for i in range(len(word_lists) + 1)])

out += ["", f"book white rook COLOR_NAMES_COUNT = {len(colors)};"]
out += text("COLOR_NAMES", "Colors", sorted(colors))
out += ["// Red, green, blue, and how much it covers"]
out += table("COLOR_VALUES", "black bishop", (color(colors[name]) for name in sorted(colors)))

# Light that covers so many of 255 steps, in millionths of full light: where each step begins. And the sine of each degree, in millionths too.
def light(part): return part / 12.92 if part <= 0.04045 else ((part + 0.055) / 1.055) ** 2.4


out += ["", "// From how much light there is to the number for it in a color: where each of the 256 numbers begins. In millionths, like all numbers in CSS."]
out += table("LIGHT_STEPS", "white rook", [0] + [round(light((step - 0.5) / 255) * 1e6) for step in range(1, 256)])
out += ["// The sine of each degree"]
out += table("SINES", "white rook", [round(math.sin(math.radians(angle)) * 1e6) for angle in range(92)])

sheet = Path(__file__).with_name("standard.css").read_text()
sheet = re.sub(r"\s+", " ", re.sub(r"/\*.*?\*/", "", sheet, flags=re.S)).strip()
usual, old = (re.sub(r" ?([{}:;,>]) ?", lambda m: m[0] if m[1] in ":>" else m[1], part) for part in sheet.split("@old;"))
out += ["", "// How a page looks that says nothing about it: os/standard.css. The second one is for old pages, and comes behind the first."]
for name, part in (("STANDARD_SHEET", usual), ("OLD_SHEET", old)):
    part = part.replace("\\", "\\\\").replace('"', '\\"')
    out.append(f'book queen<black pawn> {name} = "{part}";')
Path(__file__).with_name("css_names.pwny").write_text("\n".join(out) + "\n")
