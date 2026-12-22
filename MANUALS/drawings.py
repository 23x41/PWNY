"""Diagrams for the manual, as SVG. Boards and memory layouts are drawn from real program output."""

from html import escape

GREEN, BUFF, DARK, INK = "#4d8a63", "#f0ecd2", "#0a1d14", "#18251e"
PINK, BLUE, VIOLET, RUST, GOLD, GRAY = "#b01f68", "#1d66a8", "#6a4bbd", "#a9520f", "#7d6000", "#5d6b63"
MONO, SANS, CHESS = "Fira Code", "Lato", "DejaVu Sans"


class Svg:
    def __init__(self, width, height):
        self.width, self.height, self.parts = width, height, []

    def box(self, x, y, w, h, fill="#fff", stroke="none", line=1.2, dash=""):
        dash = f' stroke-dasharray="{dash}"' if dash else ""
        self.parts.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{fill}" '
                          f'stroke="{stroke}" stroke-width="{line}"{dash}/>')

    def text(self, x, y, text, size=12, color=INK, font=SANS, weight=400, anchor="start"):
        self.parts.append(f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" '
                          f'font-weight="{weight}" fill="{color}" text-anchor="{anchor}">{escape(text)}</text>')

    def line(self, x1, y1, x2, y2, color=GRAY, width=1.3, dash=""):
        dash = f' stroke-dasharray="{dash}"' if dash else ""
        self.parts.append(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" '
                          f'stroke-width="{width}"{dash}/>')

    def arrow(self, points, color=GRAY, width=1.5):
        """A line through the points with a head at the last one."""
        (x1, y1), (x2, y2) = points[-2:]
        length = ((x2 - x1) ** 2 + (y2 - y1) ** 2) ** 0.5
        ux, uy = (x2 - x1) / length, (y2 - y1) / length
        bx, by = x2 - ux * 8, y2 - uy * 8
        path = " ".join(f"{x},{y}" for x, y in [*points[:-1], (bx, by)])
        self.parts.append(f'<polyline points="{path}" fill="none" stroke="{color}" stroke-width="{width}"/>')
        self.parts.append(f'<polygon points="{x2},{y2} {bx - uy * 4.2:.1f},{by + ux * 4.2:.1f} '
                          f'{bx + uy * 4.2:.1f},{by - ux * 4.2:.1f}" fill="{color}"/>')

    def __str__(self):
        return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.width}" height="{self.height}" '
                f'viewBox="-1 -1 {self.width + 2} {self.height + 2}">{"".join(self.parts)}</svg>')


def board_svg(squares, size=124, numbers=False, labels=True, glyphs=None):
    """A board with a1 at the bottom left. `squares` get a marker."""
    edge = 13 if labels else 0
    cell = size / 8
    svg = Svg(size + edge, size + edge)
    for square in range(64):
        rank, file = divmod(square, 8)
        x, y = edge + file * cell, (7 - rank) * cell
        light = (rank + file) % 2 == 1
        svg.box(round(x, 2), round(y, 2), round(cell + 0.2, 2), round(cell + 0.2, 2), BUFF if light else GREEN)
        if square in squares:
            svg.parts.append(f'<circle cx="{x + cell / 2:.2f}" cy="{y + cell / 2:.2f}" r="{cell * 0.36:.2f}" '
                             f'fill="{PINK}" stroke="#fff" stroke-width="{cell * 0.07:.2f}"/>')
        if numbers:
            svg.text(x + cell / 2, y + cell * 0.62, str(square), cell * 0.36, INK if light else "#fff",
                     MONO, 500, "middle")
        if glyphs and square in glyphs:
            glyph, color = glyphs[square]
            svg.text(x + cell / 2, y + cell * 0.8, glyph, cell * 0.82, color, CHESS, 400, "middle")
    if labels:
        small = max(7, min(11, cell * 0.5))
        for i in range(8):
            svg.text(edge + (i + 0.5) * cell, size + small + 1.5, "abcdefgh"[i], small, GRAY, SANS, 700, "middle")
            svg.text(edge - 4, (7.5 - i) * cell + small * 0.36, str(i + 1), small, GRAY, SANS, 700, "end")
    return str(svg)


def layout_svg(size, fields):
    """Bytes of a piece, 8 to a row."""
    colors = [BLUE, PINK, VIOLET, RUST, "#23773f", GOLD]
    cell, left = 50, 46
    rows = (size + 7) // 8
    svg = Svg(620, rows * 40 + 24)
    for i in range(8):
        svg.text(left + i * cell + cell / 2, 12, f"+{i}", 10, GRAY, MONO, 400, "middle")
    for byte in range(size):
        row, column = divmod(byte, 8)
        svg.box(left + column * cell, 18 + row * 40, cell, 34, "#f1f2ea", "#cfd6c9", 0.8)
    for row in range(rows):
        svg.text(left - 8, 40 + row * 40, str(row * 8), 10, GRAY, MONO, 400, "end")
    for (name, offset, length, note), color in zip(fields, colors * 9):
        done = 0
        while done < length:
            row, column = divmod(offset + done, 8)
            part = min(length - done, 8 - column)
            svg.box(left + column * cell + 1, 19 + row * 40, part * cell - 2, 32, color)
            if done == 0:
                svg.text(left + column * cell + part * cell / 2, 39 + row * 40, name,
                         11 if part * cell > len(name) * 7 else 8.5, "#fff", MONO, 600, "middle")
            done += part
    for i, ((name, offset, length, note), color) in enumerate(zip(fields, colors * 9)):
        if note:
            svg.text(left + 8 * cell + 14, 34 + i * 17, f"{name}: {note}", 10.5, color, SANS, 700)
    return str(svg)


def stack():
    svg = Svg(620, 262)
    svg.box(0, 20, 170, 74, "#f4f5ea", "#1d5a3d", 1.6)
    svg.text(16, 48, "your program", 14, INK, SANS, 900)
    svg.text(16, 70, "game.pwny", 12, GRAY, MONO)
    svg.arrow([(170, 57), (236, 57)])
    svg.box(236, 20, 148, 74, "#1d5a3d")
    svg.text(310, 49, "pwnyc", 17, "#fff", MONO, 600, "middle")
    svg.text(310, 71, "the compiler", 12, "#cfe6d7", SANS, 400, "middle")
    svg.arrow([(384, 42), (446, 42)])
    svg.box(446, 14, 174, 54, "#e9f1f8", BLUE, 1.6)
    svg.text(460, 37, "a Linux program", 13, INK, SANS, 900)
    svg.text(460, 55, "runs in your terminal", 11, GRAY)
    svg.arrow([(310, 94), (310, 130), (446, 130)])
    svg.text(322, 122, "--bare", 11, GRAY, MONO)
    svg.box(446, 100, 174, 60, "#f9f3de", GOLD, 1.6)
    svg.text(460, 125, "a disk image", 13, INK, SANS, 900)
    svg.text(460, 144, "starts a PC by itself", 11, GRAY)
    svg.arrow([(533, 160), (533, 200)], VIOLET)
    svg.box(330, 200, 290, 56, "#fff", VIOLET, 1.6, "6 4")
    svg.text(346, 224, "PwnSlopSy", 14, VIOLET, SANS, 900)
    svg.text(346, 243, "the operating system: planned, not built yet", 11, GRAY)
    return str(svg)


def ladder():
    svg = Svg(620, 218)
    steps = [("pawn", "8 bits", "♟"), ("knight", "16 bits", "♞"), ("bishop", "32 bits", "♝"), ("rook", "64 bits", "♜")]
    for i, (name, bits, glyph) in enumerate(steps):
        x, h = 40 + i * 140, 46 + i * 24
        svg.box(x, 168 - h, 112, h, ["#d7e8dc", "#a9cfb6", "#6fae86", "#2f7d52"][i])
        dark = "#fff" if i > 2 else INK
        svg.text(x + 56, 168 - h + 22, name, 13.5, dark, SANS, 900, "middle")
        svg.text(x + 56, 168 - h + 39, bits, 11, dark, MONO, 400, "middle")
        svg.text(x + 56, 162 - h, glyph, 24, INK, CHESS, 400, "middle")
    svg.arrow([(40, 186), (576, 186)], "#1d5a3d", 2)
    svg.text(40, 206, "promote: always safe", 12, "#1d5a3d", SANS, 700)
    svg.arrow([(576, 178), (40, 178)], RUST, 2)
    svg.text(576, 206, "underpromote: extra bits are dropped", 12, RUST, SANS, 700, "end")
    return str(svg)


def numbering():
    svg = board_svg(set(), 312, numbers=True)
    side = Svg(620, 330)
    side.parts.append(f'<g>{svg}</g>')
    x = 356
    side.text(x, 30, "Squares count from a1", 14, INK, SANS, 900)
    for i, line in enumerate(["a1 is 0, b1 is 1, and h1 is 7.", "Then the next rank starts: a2 is 8.",
                              "The last square, h8, is 63."]):
        side.text(x, 54 + i * 19, line, 12.5)
    side.text(x, 134, "One step", 14, INK, SANS, 900)
    for i, (code, meaning) in enumerate([("+ 1", "one file right"), ("- 1", "one file left"),
                                         ("+ 8", "one rank up"), ("- 8", "one rank down")]):
        side.text(x, 157 + i * 19, code, 12, PINK, MONO, 600)
        side.text(x + 46, 157 + i * 19, meaning, 12.5)
    side.text(x, 256, "From a number back", 14, INK, SANS, 900)
    side.text(x, 279, "file = square % 8", 12, INK, MONO)
    side.text(x, 298, "rank = square / 8", 12, INK, MONO)
    side.text(x, 318, "Both count from 0.", 12, GRAY)
    return str(side)


def anatomy():
    svg = Svg(620, 236)
    svg.box(0, 0, 360, 236, DARK)
    rows = [("?? blunder: no variable named `totl`", "#ff8078"), (" --> game.pwny:3:12", "#bdf5cf"),
            ("3 |     check (totl > 3) {", "#bdf5cf"), ("  |            ^^^^", "#ff8078"),
            ("  ! did you mean `total`?", "#7fd6ff")]
    for i, (text, color) in enumerate(rows):
        svg.parts.append(f'<text x="18" y="{40 + i * 42}" font-family="{MONO}" font-size="13" fill="{color}" '
                         f'xml:space="preserve">{escape(text)}</text>')
    notes = [("What is wrong", "?? is an error, ?! only a warning"), ("Where it is", "file : line : letter in the line"),
             ("Your line", "copied from your program"), ("The exact place", "look right above the marks"),
             ("A suggestion", "often the whole fix")]
    for i, (title, text) in enumerate(notes):
        y = 35 + i * 42
        svg.line(360, y, 384, y, GRAY, 1.2)
        svg.text(392, y - 1, title, 12.5, INK, SANS, 900)
        svg.text(392, y + 15, text, 11.5, GRAY)
    return str(svg)


def loop():
    svg = Svg(620, 196)
    svg.box(150, 10, 190, 42, "#e9f1f8", BLUE, 1.6)
    svg.text(245, 36, "perpetual (condition)", 12, INK, MONO, 600, "middle")
    svg.arrow([(245, 52), (245, 88)])
    svg.text(253, 74, "true", 11.5, GRAY, SANS, 700)
    svg.box(150, 88, 190, 60, "#f4f5ea", "#1d5a3d", 1.6)
    svg.text(245, 123, "the block", 13, INK, SANS, 900, "middle")
    svg.arrow([(150, 118), (92, 118), (92, 31), (150, 31)])
    svg.text(84, 70, "again", 11.5, GRAY, SANS, 700, "end")
    svg.text(84, 86, "tempo;", 11.5, PINK, MONO, 600, "end")
    svg.arrow([(340, 31), (440, 31)])
    svg.text(350, 24, "false", 11.5, GRAY, SANS, 700)
    svg.arrow([(340, 118), (488, 118), (488, 52)], PINK)
    svg.text(350, 111, "draw;", 11.5, PINK, MONO, 600)
    svg.box(440, 10, 170, 42, "#fff", GRAY, 1.4)
    svg.text(525, 36, "after the loop", 12.5, INK, SANS, 700, "middle")
    svg.text(150, 180, "tempo skips the rest of the block. draw leaves the loop at once.", 12, GRAY)
    return str(svg)


def pointer():
    svg = Svg(620, 128)
    svg.text(20, 22, "queen<white rook> p = &score;", 12, GRAY, MONO)
    svg.box(20, 44, 150, 46, "#fbe9f2", PINK, 1.6)
    svg.text(95, 72, "address of score", 11.5, INK, SANS, 700, "middle")
    svg.text(95, 108, "p", 14, PINK, MONO, 600, "middle")
    svg.arrow([(170, 67), (340, 67)], PINK, 2)
    svg.text(255, 58, "*p follows it", 11.5, PINK, SANS, 700, "middle")
    svg.box(340, 44, 150, 46, "#e9f1f8", BLUE, 1.6)
    svg.text(415, 73, "41", 17, INK, MONO, 600, "middle")
    svg.text(415, 108, "score", 14, BLUE, MONO, 600, "middle")
    return str(svg)


def chain():
    svg = Svg(620, 96)
    for i, (name, value) in enumerate([("a", "1"), ("b", "3"), ("c", "5")]):
        x = 10 + i * 205
        svg.box(x, 22, 62, 42, "#e9f1f8", BLUE, 1.5)
        svg.box(x + 62, 22, 82, 42, "#fbe9f2", PINK, 1.5)
        svg.text(x + 31, 48, value, 14, INK, MONO, 600, "middle")
        svg.text(x + 103, 47, "vacant" if i == 2 else "next", 11.5, INK, MONO, 500, "middle")
        svg.text(x + 4, 84, name, 12.5, GRAY, MONO, 600)
        if i < 2:
            svg.arrow([(x + 144, 43), (x + 205, 43)], PINK, 2)
    return str(svg)


def text_bytes():
    svg = Svg(620, 104)
    letters = [("e", "101"), ("4", "52"), ("!", "33"), ("\\0", "0")]
    svg.text(0, 47, "\"e4!\"", 15, "#2a7236", MONO, 600)
    svg.arrow([(58, 42), (118, 42)], PINK, 2)
    for i, (letter, code) in enumerate(letters):
        x = 118 + i * 64
        svg.box(x, 20, 64, 46, "#f4f5ea" if i < 3 else "#fbe9e8", GRAY, 1.1)
        svg.text(x + 32, 42, letter, 15, INK, MONO, 600, "middle")
        svg.text(x + 32, 59, code, 10.5, GRAY, MONO, 400, "middle")
        svg.text(x + 32, 84, f"text[{i}]", 10.5, GRAY, MONO, 400, "middle")
    svg.text(390, 40, "The zero byte marks the end.", 12.5, INK, SANS, 700)
    svg.text(390, 58, "Pwny adds it for you.", 12, GRAY)
    return str(svg)


def pipeline():
    svg = Svg(620, 150)
    boxes = [("Opening", "lexer.rs, parser.rs", "reads your text", "#d7e8dc", INK),
             ("Middlegame", "ir.rs", "checks and simplifies", "#8dc1a0", INK),
             ("Endgame", "codegen.rs", "writes assembly", "#1d5a3d", "#fff")]
    svg.text(0, 24, "game.pwny", 12, GRAY, MONO, 600)
    for i, (title, file, what, fill, ink) in enumerate(boxes):
        x = i * 172
        svg.box(x, 36, 148, 78, fill)
        svg.text(x + 12, 60, title, 14.5, ink, SANS, 900)
        svg.text(x + 12, 80, what, 11.5, ink)
        svg.text(x + 12, 100, file, 9.8, ink, MONO)
        svg.arrow([(x + 148, 75), (x + 172, 75)])
    svg.box(516, 36, 104, 78, "#fff", GRAY, 1.4)
    svg.text(568, 64, "nasm", 13, INK, MONO, 600, "middle")
    svg.text(568, 82, "then ld", 11.5, INK, MONO, 400, "middle")
    svg.text(568, 102, "the program", 11, GRAY, SANS, 400, "middle")
    for x, text in [(148, "syntax tree"), (320, "simple steps"), (492, "assembly")]:
        svg.line(x + 12, 80, x + 12, 126, GRAY, 0.8, "2 3")
        svg.text(x + 12, 140, text, 11, GRAY, SANS, 700, "middle")
    return str(svg)


def startup():
    svg = Svg(620, 232)
    steps = [("1", "Power on", "The BIOS, built into the PC, checks the hardware and looks for a disk."),
             ("2", "Boot sector", "It loads the first 512 bytes of the image at 0x7c00 and jumps there."),
             ("3", "Load the rest", "The BIOS reads your program piece by piece, and each goes to 0x900000."),
             ("4", "Set up memory", "It maps the first 4 GiB, so every address means itself."),
             ("5", "64-bit mode", "It switches the CPU from 16-bit to 64-bit mode."),
             ("6", "Your opening", "It jumps to the first instruction of opening. Now it's all yours.")]
    svg.line(16, 16, 16, 208, "#b9c9bd", 2.5)
    for i, (number, title, text) in enumerate(steps):
        y = 18 + i * 38
        last = i == 5
        svg.parts.append(f'<circle cx="16" cy="{y}" r="13" fill="{PINK if last else "#1d5a3d"}"/>')
        svg.text(16, y + 4.5, number, 12.5, "#fff", MONO, 600, "middle")
        svg.text(44, y + 4.5, title, 13.5, INK, SANS, 900)
        svg.text(158, y + 4.5, text, 12, "#3c4d44")
    return str(svg)


def memorymap():
    svg = Svg(620, 396)
    rows = [("", "Your variables", "global variables that start with 0", "#e9f4e9", "#23773f", 34),
            ("", "Your program", "code, strings and book values: up to 4 MiB", "#e9f4e9", "#23773f", 62),
            ("0x900000", "Stack", "8 MiB, grows down from the top", "#e9f1f8", BLUE, 62),
            ("0x100000", "Device memory", "the text screen is at 0xb8000", "#f9f3de", GOLD, 62),
            ("0x90000", "Free", "only used while your program is loaded", "#fff", "#c4ccc0", 34),
            ("0x7e00", "Boot sector", "512 bytes; holds the CPU's segment table", "#fbe9f2", PINK, 34),
            ("0x7c00", "Free", "not used by Pwny", "#fff", "#c4ccc0", 28),
            ("0x7000", "Page tables", "the CPU's map of memory: leave them alone", "#efecf8", VIOLET, 34),
            ("0x1000", "BIOS data", "left over from starting up", "#f1f2ea", "#c4ccc0", 28)]
    y = 4
    for address, title, text, fill, stroke, height in rows:
        svg.box(96, y, 330, height, fill, stroke, 1.4)
        svg.text(88, y + 10, address, 11, GRAY, MONO, 500, "end")
        svg.text(110, y + height / 2 + (-3 if height > 50 else 4.5), title, 13, INK, SANS, 900)
        if height > 50:
            svg.text(110, y + height / 2 + 15, text, 11.5, "#3c4d44")
        else:
            svg.text(204, y + height / 2 + 4.5, text, 11, "#3c4d44")
        y += height
    svg.text(88, y + 2, "0x0", 11, GRAY, MONO, 500, "end")
    svg.arrow([(450, 108), (450, 156)], BLUE, 2)
    svg.text(460, 136, "stack grows down", 11.5, BLUE, SANS, 700)
    svg.text(450, 230, "Not drawn to scale.", 11.5, GRAY)
    svg.text(450, 248, "Higher addresses are", 11.5, GRAY)
    svg.text(450, 263, "at the top.", 11.5, GRAY)
    return str(svg)


VGA = [("black", "#000000"), ("blue", "#0000aa"), ("green", "#00aa00"), ("cyan", "#00aaaa"),
       ("red", "#aa0000"), ("magenta", "#aa00aa"), ("brown", "#aa5500"), ("light gray", "#aaaaaa"),
       ("dark gray", "#555555"), ("light blue", "#5555ff"), ("light green", "#55ff55"),
       ("light cyan", "#55ffff"), ("light red", "#ff5555"), ("light magenta", "#ff55ff"),
       ("yellow", "#ffff55"), ("white", "#ffffff")]


def palette():
    svg = Svg(620, 112)
    for i, (name, color) in enumerate(VGA):
        x, y = (i % 8) * 77, (i // 8) * 56
        bright = sum(int(color[j: j + 2], 16) * w for j, w in ((1, 0.3), (3, 0.59), (5, 0.11))) > 130
        svg.box(x, y, 72, 34, color, "#9aa79c", 0.8)
        svg.text(x + 36, y + 22, str(i), 13, "#000" if bright else "#fff", MONO, 600, "middle")
        svg.text(x + 36, y + 47, name, 10, GRAY, SANS, 700, "middle")
    return str(svg)


def cell():
    svg = Svg(620, 112)
    svg.box(10, 22, 250, 40, "#e9f1f8", BLUE, 1.6)
    svg.text(135, 47, "letter", 13.5, INK, SANS, 900, "middle")
    svg.box(260, 22, 125, 40, "#f9f3de", GOLD, 1.6)
    svg.text(322, 47, "background", 12.5, INK, SANS, 900, "middle")
    svg.box(385, 22, 125, 40, "#fbe9f2", PINK, 1.6)
    svg.text(447, 47, "text color", 12.5, INK, SANS, 900, "middle")
    svg.text(135, 80, "first byte: an ASCII code", 11.5, GRAY, SANS, 400, "middle")
    svg.text(385, 80, "second byte: background * 16 + text color", 11.5, GRAY, SANS, 400, "middle")
    svg.text(135, 14, "8 bits", 10.5, GRAY, MONO, 400, "middle")
    svg.text(322, 14, "4 bits", 10.5, GRAY, MONO, 400, "middle")
    svg.text(447, 14, "4 bits", 10.5, GRAY, MONO, 400, "middle")
    svg.text(10, 104, "Example: 2 * 16 + 15 is white text on green.", 12, INK, SANS, 700)
    return str(svg)


def tasks():
    dark, light = "#10201a", "#fff"
    glyphs = {4: ("♚", dark), 0: ("♜", dark), 3: ("♛", dark), 12: ("♟", dark), 11: ("♟", dark), 27: ("♟", dark),
              18: ("♞", dark)}
    svg = Svg(620, 232)
    svg.parts.append(f"<g>{board_svg(set(), 208, glyphs=glyphs)}</g>")
    x = 252
    rows = [("♚", "The system itself", "Always on e1. It shares out the turns."),
            ("♛", "An urgent task", "Gets the longest turns: 9 ticks."),
            ("♜", "An important task", "5 ticks in each turn."),
            ("♞", "A normal task", "3 ticks, the same as a bishop."),
            ("♟", "Small background tasks", "1 tick each. They still always get a turn.")]
    for i, (glyph, title, text) in enumerate(rows):
        y = 26 + i * 41
        svg.text(x + 12, y + 8, glyph, 25, INK, CHESS, 400, "middle")
        svg.text(x + 38, y, title, 13, INK, SANS, 900)
        svg.text(x + 38, y + 16, text, 12, GRAY)
    return str(svg)


def turns():
    svg = Svg(620, 92)
    order = [("♛", 9, VIOLET), ("♜", 5, RUST), ("♞", 3, BLUE), ("♟", 1, "#23773f"), ("♛", 9, VIOLET),
             ("♜", 5, RUST)]
    x, unit = 0, 18.6
    for glyph, ticks, color in order:
        width = ticks * unit
        shown = min(width, 620 - x)
        svg.box(round(x, 1), 14, round(shown - 1.5, 1), 40, color)
        svg.text(x + shown / 2, 42, glyph, 21, "#fff", CHESS, 400, "middle")
        if ticks > 1:
            svg.text(x + shown / 2, 70, f"{ticks} ticks", 10.5, GRAY, MONO, 400, "middle")
        x += width
    svg.text(0, 88, "time", 11, GRAY, SANS, 700)
    svg.arrow([(30, 84), (616, 84)], GRAY, 1.2)
    return str(svg)


DRAWINGS = {f.__name__: f for f in (stack, ladder, numbering, anatomy, loop, pointer, chain, text_bytes, pipeline,
                                    startup, memorymap, palette, cell, tasks, turns)}
