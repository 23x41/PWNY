"""Fonts for Chromium in which every sign is as wide as in os/fonts.pwny. Only for layout.py's comparison, so `cargo test` doesn't need it. Needs fontTools."""
import os, struct, subprocess
from fontTools.fontBuilder import FontBuilder

RANGES = [(0x20, 0x250), (0x370, 0x530), (0x2000, 0x2070), (0x2190, 0x2200), (0x25a0, 0x2600)]
LARGEST = 128


def make_fonts(program, folder):
    """`program` is made from widths.pwny. Each size and style has its own font: in F16_1.ttf are bold letters of 16 pixels. 2 is for letters of equal width."""
    os.makedirs(folder, exist_ok=True)
    out = subprocess.run([program], input=b''.join(struct.pack('<2I', *r) for r in RANGES), capture_output=True, check=True).stdout
    widths, at = {}, 0
    for begin, end in RANGES:
        for size in range(1, LARGEST + 1):
            for style in range(4):
                widths.setdefault((size, style), {}).update(zip(range(begin, end), struct.unpack_from(f'<{end - begin}I', out, at)))
                at += 4 * (end - begin)
    assert at == len(out)
    for (size, style), signs in widths.items():
        unit = 100
        # 0xad and other invisible signs are left to Chromium.
        names = {sign: f'u{sign:04x}' for sign in signs if sign != 0xad and not 0x200b <= sign < 0x2010 and not 0x2028 <= sign < 0x202f and sign < 0x2060 or sign > 0x2070}
        order = ['.notdef'] + list(names.values())
        font = FontBuilder(size * unit, isTTF=True)
        font.setupGlyphOrder(order)
        font.setupCharacterMap(names)
        font.setupGlyf({name: __import__('fontTools.ttLib.tables._g_l_y_f', fromlist=['Glyph']).Glyph() for name in order})
        font.setupHorizontalMetrics({'.notdef': (size * unit // 2, 0), **{name: (signs[sign] * unit, 0) for sign, name in names.items()}})
        above, below = above_below(size)
        font.setupHorizontalHeader(ascent=above * unit, descent=-below * unit, lineGap=0)
        font.setupNameTable(dict(familyName='F', styleName='Regular'))
        font.setupOS2(sTypoAscender=above * unit, sTypoDescender=-below * unit, sTypoLineGap=0, usWinAscent=above * unit, usWinDescent=below * unit,
                      xAvgCharWidth=signs[0x30] * unit, sxHeight=round(size * unit * 0.546875), version=4)
        font.setupPost()
        font.save(f'{folder}/F{size}_{style}.ttf')


def above_below(size):
    """How much room a letter has above and below the line, as in os/lines.pwny"""
    return (size * 928 + 500) // 1000, (size * 236 + 500) // 1000
