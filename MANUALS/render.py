"""Turns the manual's chapters and the results of their examples into a PDF. Used by build.py."""

import base64
import html
import io
import re
import subprocess

from build import HERE, ROOT, WIDEST, Problem
from drawings import DRAWINGS, board_svg, layout_svg

esc = html.escape

# ---------------------------------------------------------------- coloring code

PWNY_TOKENS = re.compile(r"""
    (?P<comment>//[^\n]*)
  | (?P<string>"(?:[^"\\\n]|\\.)*"?)
  | (?P<letter>'(?:[^'\\\n]|\\.)')
  | (?P<number>\b(?:0x[0-9a-fA-F_]+|\d[\d_]*)\b)
  | (?P<square>\b[a-h][1-8]\b)
  | (?P<type>\b(?:white|black|pawn|knight|bishop|rook|queen|king|board)\b)
  | (?P<keyword>\b(?:opening|play|piece|import|book|asm|check|else|perpetual|draw|tempo|checkmate|resign
        |castle|promote|underpromote|in|to)\b)
  | (?P<constant>\b(?:true|false|vacant)\b)
  | (?P<call>\b[A-Za-z_]\w*(?=\())
  | (?P<rest>\w+|\s+|.)
""", re.X)


def color_pwny(code):
    out = []
    for match in PWNY_TOKENS.finditer(code):
        kind, text = match.lastgroup, match[0]
        # `to` and `in` are also fine as field names, like `m.to` and `to:`.
        after, before = code[match.end(): match.end() + 1], code[: match.start()]
        if text == "to" and (before.endswith((".", "pawn ", "board ", "{ ", ", ")) or after in ":;,)"):
            kind = "rest"
        out.append(esc(text) if kind == "rest" else f'<i class="{kind}">{esc(text)}</i>')
    return "".join(out)


def color_asm(code):
    lines = []
    for line in code.split("\n"):
        body, mark, comment = line.partition(";")
        body = esc(body)
        body = re.sub(r"^(\s*[.\w]+:)", r'<i class="call">\1</i>', body)
        body = re.sub(r"^(\s+)([a-z]\w*)", r'\1<i class="keyword">\2</i>', body)
        lines.append(body + (f'<i class="comment">;{esc(comment)}</i>' if mark else ""))
    return "\n".join(lines)


def color_message(text):
    lines = []
    for line in text.rstrip("\n").split("\n"):
        shown = esc(line)
        shown = re.sub(r"^(\?\? blunder)", r'<b class="blunder">\1</b>', shown)
        shown = re.sub(r"^(\?! dubious)", r'<b class="dubious">\1</b>', shown)
        shown = re.sub(r"^(\s+\| \s*)(\^+)$", r'\1<b class="blunder">\2</b>', shown)
        shown = re.sub(r"^(\s+)(! .*)$", r'\1<b class="hint">\2</b>', shown)
        lines.append(shown)
    if "?! dubious" in text and "?? blunder" not in text:
        lines = [l.replace('class="blunder">^', 'class="dubious">^') for l in lines]
    return "\n".join(lines)


def check_width(block, text, limit=WIDEST):
    for line in text.split("\n"):
        if len(line) > limit:
            block.fail(f"this line is {len(line)} letters wide, the limit is {limit}:\n{line}")


def listing(code, name=None, numbers=False, colored=None):
    lines = (colored or color_pwny(code)).rstrip("\n").split("\n")
    rows = "".join(
        f'<div class="line">{f"<span class=n>{i}</span>" if numbers else ""}{line or " "}</div>'
        for i, line in enumerate(lines, 1))
    top = f'<div class="file">{esc(name)}</div>' if name else ""
    size = " long" if len(lines) > 26 else ""
    # Functions from the project's own files can have longer lines. Print those a bit smaller.
    widest = max(map(len, code.split("\n")))
    small = f' style="font-size: {8.5 * WIDEST / widest:.2f}pt"' if widest > WIDEST else ""
    return f'<div class="code{size}{" numbered" if numbers else ""}">{top}<pre{small}>{rows}</pre></div>'


def screen(content, label="output"):
    size = " long" if content.count("\n") > 30 else ""
    return (f'<div class="screen{size}"><div class="label">{esc(label)}</div>'
            f"<pre>{content or ' '}</pre></div>")


# ---------------------------------------------------------------- blocks

def show_pwny(block):
    name = next((f for f in block.flags if f.endswith(".pwny")), None)
    out = []
    code = block.text.rstrip("\n")
    result = block.result or {}
    if not block.has("hide"):
        numbers = block.has("numbers") or any(block.has(f) for f in ("fail", "resign", "warn"))
        check_width(block, code, 106 if block.get("file") else 82 if numbers else WIDEST)
        out.append(listing(code, name, numbers))
    if block.has("quiet"):
        return "".join(out)
    if result.get("message"):
        check_width(block, result["message"])
        out.append(screen(color_message(result["message"]), "pwnyc says"))
    if result.get("asm"):
        text = result["asm"]
        start = text.index(block.get("from"))
        text = text[start: text.index(block.get("to"), start)].rstrip()
        out.append(listing(text, "what pwnyc makes of it", colored=color_asm(text)))
    text = "" if block.has("noserial") else result.get("out", "")
    if text:
        text = text.rstrip("\n")
        check_width(block, text)
        shown = esc(text)
        label = "serial port" if block.has("bare") else "output"
        if result.get("err"):
            shown += "\n" + f'<b class="blunder">{esc(result["err"].rstrip())}</b>'
        out.append(screen(shown, label))
    elif result.get("err"):
        out.append(screen(f'<b class="blunder">{esc(result["err"].rstrip())}</b>', "output"))
    if result.get("status") and not block.has("resign"):
        out.append(f'<p class="status">Exit status: <b>{result["status"]}</b></p>')
    if result.get("shot"):
        out.append(picture(result["shot"], block.get("caption", "")))
    everything = "".join(out)
    lines = (0 if block.has("hide") else code.count("\n")) + sum(
        result.get(key, "").count("\n") for key in ("out", "message"))
    keep = " keep" if lines < 28 else ""
    return f'<div class="example{keep}">{everything}</div>'


def picture(ppm, caption):
    from PIL import Image
    image = Image.open(io.BytesIO(ppm))
    data = io.BytesIO()
    # Twice the size keeps the letters sharp in print.
    image.resize((image.width * 2, image.height * 2), Image.NEAREST).quantize(32).save(data, "PNG")
    source = base64.b64encode(data.getvalue()).decode()
    note = f"<figcaption>{inline(caption)}</figcaption>" if caption else ""
    return (f'<figure class="monitor"><img src="data:image/png;base64,{source}" '
            f'alt="Picture of the screen">{note}</figure>')


def show_shell(block):
    lines = []
    for command, out in block.result:
        if command.startswith("$ "):
            lines.append(f'<b class="prompt">$</b> <b class="typed">{esc(command[2:])}</b>')
        else:
            lines.append(esc(command))
        check_width(block, command)
        out = out.strip("\n")
        if out:
            check_width(block, out)
            lines.append(color_message(out))
    return screen("\n".join(lines), "terminal")


def show_boards(block):
    size = int(block.get("size", 146))
    cells = []
    for caption, code, squares in block.result:
        code = "" if block.has("nocode") else f'<code>{esc(code)}</code>'
        cells.append(f'<div class="mini">{board_svg(squares, size)}'
                     f"<div class=cap>{inline(caption)}</div>{code}</div>")
    return f'<div class="boards">{"".join(cells)}</div>'


def show_message(block):
    fields = block.result
    mark = "?!" if block.has("warn") else "??"
    kind = "dubious" if block.has("warn") else "blunder"
    code = fields["code"].replace("\\n ", "\n").replace("DEEP", "((((... 1,000 more ...))))")
    check_width(block, code)
    says = re.sub(r"`([^`]+)`", r"<code>\1</code>", esc(fields["says"]))
    return (f'<div class="message {kind}"><div class="says"><span>{mark}</span> {says}</div>'
            f"<p>{inline(fields['why'])}</p>"
            f'<p class="fix"><b>Fix:</b> {inline(fields["fix"])}</p>'
            f"<pre>{color_pwny(code)}</pre></div>")


def show_drawing(block):
    name = block.flags[0]
    if name not in DRAWINGS:
        block.fail(f"there is no drawing called {name}")
    caption = block.text.strip()
    note = f"<figcaption>{inline(caption)}</figcaption>" if caption else ""
    return f'<figure class="drawing">{DRAWINGS[name]()}{note}</figure>'


def show_layout(block):
    note = block.get("caption", "")
    note = f"<figcaption>{inline(note)}</figcaption>" if note else ""
    return f'<figure class="drawing">{layout_svg(**block.result)}{note}</figure>'


# ---------------------------------------------------------------- text

def inline(text):
    """Markdown for a single line."""
    import markdown
    out = markdown.markdown(links(text), extensions=["smarty"])
    return re.sub(r"^<p>(.*)</p>$", r"\1", out, flags=re.S)


class Book:
    """Numbers, index entries and exercises, collected while chapters are rendered."""
    chapters = {}
    index = {}
    exercises = {}
    sample = ""


def links(text):
    def reference(match):
        name = match[1]
        if name not in Book.chapters:
            raise Problem(f"there is no chapter called {name}")
        return f'<a class="ref" href="#ch-{name}">Chapter {Book.chapters[name]}</a>'

    def entry(match):
        term, _, shown = match[1].partition("|")
        term = term.replace("&#124;", "|")
        places = Book.index.setdefault(term, [])
        places.append(f"ix-{len(Book.index)}-{len(places)}-{abs(hash(term)) % 10 ** 6}")
        return f'<span class="ix" id="{places[-1]}"></span>{shown}'

    text = re.sub(r"\{ref:([\w-]+)\}", reference, text)
    return re.sub(r"\{ix:([^}]+)\}", entry, text)


def ascii_table():
    head = "".join(f"<th>{i:x}</th>" for i in range(16))
    rows = ""
    for high in range(2, 8):
        cells = ""
        for low in range(16):
            code = high * 16 + low
            letter = {32: "space", 127: ""}.get(code, esc(chr(code)))
            cells += f"<td><b>{letter}</b><small>{code}</small></td>"
        rows += f"<tr><th>0x{high}0</th>{cells}</tr>"
    return f'<table class="ascii"><thead><tr><th></th>{head}</tr></thead><tbody>{rows}</tbody></table>'


def show_exercises(chapter, block):
    rows = []
    number = Book.chapters[chapter.name]
    for i, line in enumerate(block.text.strip().splitlines(), 1):
        name, _, question = line.partition(" | ")
        if not question:
            block.fail("write exercises as `name | question`")
        Book.exercises[name] = (f"{number}.{i}", question)
        rows.append(f'<li id="ex-{name}"><span class="q">{number}.{i}</span> {inline(question)} '
                    f'<a class="answer" href="#an-{name}">Answer</a></li>')
    return f'<div class="exercises"><h3>Your move</h3><ol>{"".join(rows)}</ol></div>'


def show_chapter(chapter, number, color):
    import markdown
    text = links(chapter.body)

    def answer(match):
        if match[1] not in Book.exercises:
            raise Problem(f"{chapter.path.name}: there is no exercise called {match[1]}")
        place, question = Book.exercises[match[1]]
        return (f'<div class="answer-head" id="an-{match[1]}"><a href="#ex-{match[1]}">{place}</a> '
                f"<span>{inline(question)}</span></div>\n")

    text = re.sub(r"^\{answer:([\w-]+)\}$", answer, text, flags=re.M)
    body = markdown.markdown(text, extensions=[
        "tables", "def_list", "attr_list", "admonition", "md_in_html", "sane_lists", "smarty"])
    shows = {
        "pwny": show_pwny, "sh": show_shell, "boards": show_boards, "message": show_message,
        "drawing": show_drawing, "layout": show_layout,
        "exercises": lambda b: show_exercises(chapter, b),
        "html": lambda b: links(b.text.replace("@@ASCII@@", ascii_table())),
        "code": lambda b: listing(b.text, b.get("name"), colored=color_asm(b.text)
                                  if b.has("asm") else esc(b.text)),
    }

    def place(match):
        block = chapter.blocks[int(match[1])]
        if block.kind not in shows:
            block.fail(f"unknown kind of block: {block.kind}")
        if block.has("sample"):
            Book.sample = shows[block.kind](block)
            return ""
        return shows[block.kind](block)

    def drop_hidden(match):
        block = chapter.blocks[int(match[1])]
        return "" if block.has("hide") and block.has("part") else match[0]

    body = re.sub(r"<p>@@BLOCK(\d+)@@</p>\s*", drop_hidden, body)
    if re.search(r'<p>(<span class="ix" id="[^"]*"></span>)+</p>', body):
        raise Problem(f"{chapter.path.name}: an index entry stands alone; put it at the start of a sentence")
    # A line that introduces a block stays on the same page as the block.
    body = re.sub(r"<p>((?:(?!<p>|</p>).)*:(?:</a>|</span>)*</p>\s*<p>@@BLOCK)", r'<p class="intro">\1', body,
                  flags=re.S)
    body = re.sub(r"<p>@@BLOCK(\d+)@@</p>", place, body)
    if "@@BLOCK" in body:
        raise Problem(f"{chapter.path.name}: a block is in a place where it can't be shown")

    # A paragraph like "12. First..." turns into a list and loses its number.
    for items in re.findall(r"<ol>(.*?)</ol>", body, flags=re.S):
        if items.count("<li>") == 1:
            raise Problem(f"{chapter.path.name}: a list with one item: {items.strip()[:60]}")

    body = re.sub(r"<code>(https://[^<]+)</code>", r'<a class="web" href="\1"><code>\1</code></a>', body)

    # Short tables stay in one piece.
    body = re.sub(r"<table>(?:(?!</table>).)*</table>", lambda m: m[0] if m[0].count("<tr>") > 14 else
                  m[0].replace("<table>", '<table class="keep">', 1), body, flags=re.S)

    title = re.search(r"<h1>(.*?)</h1>", body)
    if not title:
        raise Problem(f"{chapter.path.name}: no title")
    chapter.title = title[1]
    chapter.sections = []
    count = 0

    def section(match):
        nonlocal count
        count += 1
        name = f"s-{chapter.name}-{count}"
        chapter.sections.append((name, f"{number}.{count}", match[1]))
        return f'<h2 id="{name}"><span class="no">{number}.{count}</span>{match[1]}</h2>'

    body = re.sub(r"<h2>(.*?)</h2>", section, body)
    body = body.replace(title[0], (
        f'<h1 id="ch-{chapter.name}" data-title="{number}\u2002 {re.sub("<.*?>", "", title[1])}">'
        f'<span class="no">{number}</span>{title[1]}</h1>'), 1)
    # The first paragraph says what the chapter is for.
    body = body.replace("</h1>\n<p>", '</h1>\n<p class="lead">', 1)
    return f'<section class="chapter p-{chapter.part[0]}">{body}</section>'


# ---------------------------------------------------------------- front and back

def cover_knight(columns, rows):
    """A knight drawn with the source code of the move generator. The mane is pink."""
    from PIL import Image, ImageDraw, ImageFont
    font = subprocess.run(["fc-match", "-f", "%{file}", "DejaVu Sans:style=Book"],
                          capture_output=True, text=True).stdout
    # Letters are narrower than lines are high, so draw on a grid with the same shape.
    scale, wide, high = 4, 3.36, 6.3
    image = Image.new("L", (int(columns * wide * scale), int(rows * high * scale)))
    pen = ImageDraw.Draw(image)
    size = int(image.width * 1.02)
    face = ImageFont.truetype(font, size)
    box = pen.textbbox((0, 0), "♞", font=face)
    left = (image.width - (box[2] - box[0])) // 2 - box[0] + int(image.width * 0.06)
    pen.text((left, int(image.height * 0.055) - box[1]), "♞", font=face, fill=255)
    grid = image.resize((columns, rows), Image.BOX).load()
    inside = [[grid[x, y] > 120 for x in range(columns)] for y in range(rows)]

    source = (ROOT / "examples/13_perft.pwny").read_text()
    letters = re.sub(r"\s+", " ", source)
    out, at = [], 0
    lit = [y for y in range(rows) if any(inside[y])]
    top, bottom = lit[0], lit[-1]
    for y in range(rows):
        edge = max((x for x in range(columns) if inside[y][x]), default=-1)
        height = (y - top) / max(1, bottom - top)
        line, kind, run = [], None, ""
        for x in range(columns):
            letter = letters[at % len(letters)]
            at += 1
            if not inside[y][x]:
                new = "o"
            elif height < 0.74 and edge - x < 13 - 9 * height:
                new = "m"
            else:
                new = f"k{min(4, int(height * 5))}" if 0 <= height <= 1 else "k4"
            if new != kind:
                if run:
                    line.append(f"<i class={kind}>{esc(run)}</i>")
                kind, run = new, ""
            run += letter
        line.append(f"<i class={kind}>{esc(run)}</i>")
        out.append("".join(line))
    return "\n".join(out)


def front(parts, edition, date, version):
    return f"""
<section class="cover">
  <pre class="knight">{cover_knight(182, 126)}</pre>
  <div class="plate">
    <div class="name">PwnSlopSy</div>
    <div class="what">The Manual</div>
    <div class="sub">The Pwny language, the pwnyc compiler,<br>and the machine underneath</div>
    <div class="row">♟♞♝♜♛♚</div>
    <div class="edition">{edition} &nbsp;/&nbsp; {date} &nbsp;/&nbsp; pwnyc {version}</div>
  </div>
</section>"""


def contents(parts, chapters, numbers):
    out = ['<section class="contents"><h1 id="contents">Contents</h1><div class="toc">']
    for part in parts:
        mine = [c for c in chapters if c.part is part]
        if not mine:
            continue
        out.append(f'<div class="tocpart p-{part[0]}"><a href="#part-{part[0]}">'
                   f'<span class="glyph">{part[2]}</span> {part[4]}</a></div>')
        for c in mine:
            out.append(f'<div class="tocch p-{part[0]}"><a href="#ch-{c.name}">'
                       f'<span class="no">{numbers[c.name]}</span>{c.title}</a></div>')
            for name, _, title in c.sections:
                out.append(f'<div class="tocsec"><a href="#{name}">{title}</a></div>')
    if Book.index:
        out.append('<div class="tocch p-ref"><a href="#the-index"><span class="no"></span>Index</a></div>')
    out.append("</div></section>")
    return "".join(out)


def part_page(part, chapters, numbers):
    key, piece, glyph, value, title, about = part[:6]
    mine = [c for c in chapters if c.part is part]
    rows = "".join(f'<li><a href="#ch-{c.name}"><span>{numbers[c.name]}</span> {c.title}</a></li>'
                   for c in mine)
    worth = {"king": "The king. Lose it and the game is over.", "ref": "Where every move is written down."
             }.get(key, f"Worth {value} point{'s' if value != '1' else ''}.")
    return f"""
<section class="opener o-{key}" id="part-{key}">
  <div class="big">{glyph}</div>
  <div class="inside">
    <div class="worth">{piece} &nbsp; {worth if key != 'king' else worth}</div>
    <h1 class="part">{title}</h1>
    <p>{about}</p>
    <ol>{rows}</ol>
  </div>
</section>"""


def index_pages():
    def key(term):
        return re.sub(r"[^a-z0-9]", "", term.lower()) or term

    out = ['<section class="index chapter p-ref"><h1 id="the-index" class="plain">Index</h1><div class="cols">']
    letter = None
    symbols = sorted((t for t in Book.index if not key(t)[0].isalpha()), key=key)
    words = sorted((t for t in Book.index if key(t)[0].isalpha()), key=key)
    for term in symbols + words:
        first = key(term)[0].upper() if key(term)[0].isalpha() else "Signs and numbers"
        if first != letter:
            letter = first
            out.append(f'<div class="letter">{letter}</div>')
        shown = re.sub(r"`([^`]+)`", r"<code>\1</code>", esc(term))
        pages = "".join(f'<a href="#{place}"></a>' for place in Book.index[term])
        out.append(f'<div class="entry">{shown} {pages}</div>')
    out.append("</div></section>")
    return "".join(out)


def style(parts):
    css = (HERE / "style.css").read_text()
    for i, part in enumerate(parts):
        key, glyph, color = part[0], part[2], part[6]
        # A colored tab on the page edge, lower for each part, so the parts show in a closed book.
        tab = (f'<svg xmlns="http://www.w3.org/2000/svg" width="30" height="84" viewBox="0 0 30 84">'
               f'<rect width="30" height="84" fill="{color}"/>'
               f'<text x="15" y="51" font-family="DejaVu Sans" font-size="23" fill="#fff" '
               f'text-anchor="middle">{glyph}</text></svg>')
        data = base64.b64encode(tab.encode()).decode()
        css += f"""
.p-{key} {{ --c: {color}; }}
.chapter.p-{key} {{ page: p-{key}; }}
.o-{key} {{ page: o-{key}; background: {color}; }}
@page o-{key} {{ margin: 0; background: {color}; }}
@page p-{key} {{
  background: url(data:image/svg+xml;base64,{data}) right -27mm top {i * 33 + 2}mm no-repeat;
  @top-left {{ color: {color}; }}
  @bottom-right {{ background: {color}; }}
}}"""
    return css


def write_pdf(parts, chapters, wanted, numbers, output, edition, date):
    from weasyprint import CSS, HTML
    for font in ("Lato", "Fira Code", "DejaVu Sans"):
        found = subprocess.run(["fc-match", "-f", "%{family}", font], capture_output=True, text=True).stdout
        if font not in found:
            raise Problem(f"the font {font} isn't installed; MANUALS/README.md lists the packages")
    Book.chapters = numbers
    version = re.search(r'version = "(.*?)"', (ROOT / "Cargo.toml").read_text())[1]
    colors = {part[0]: part[6] for part in parts}
    bodies = {}
    for chapter in wanted:
        bodies[chapter.name] = show_chapter(chapter, numbers[chapter.name], colors[chapter.part[0]])
    if len(wanted) == len(chapters):
        answered = set(re.findall(r'id="an-([\w-]+)"', "".join(bodies.values())))
        if set(Book.exercises) != answered:
            raise Problem(f"exercises without an answer: {set(Book.exercises) - answered}")
    preface = (HERE / "src/preface.html").read_text()
    preface = preface.replace("@@SAMPLE@@", Book.sample)
    out = [front(parts, edition, date, version)] if len(wanted) == len(chapters) else []
    if len(wanted) == len(chapters):
        out += [links(preface), contents(parts, wanted, numbers)]
    for part in parts:
        mine = [c for c in wanted if c.part is part]
        if mine and len(wanted) == len(chapters):
            out.append(part_page(part, wanted, numbers))
        out += [bodies[c.name] for c in mine]
    if len(wanted) == len(chapters):
        out += [index_pages(), '<section class="back"><div>♞</div><p>Good game.</p></section>']
    page = f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<title>PwnSlopSy: The Manual</title><meta name="author" content="The PWNY project">
<meta name="description" content="The Pwny language, the pwnyc compiler, and bare-metal programs">
<meta name="keywords" content="Pwny, pwnyc, PwnSlopSy, chess, compiler, operating system">
</head><body>{"".join(out)}</body></html>"""
    page = page.replace("@@VERSION@@", version).replace("@@EDITION@@", edition).replace("@@DATE@@", date)
    document = HTML(string=page, base_url=str(HERE)).render(stylesheets=[CSS(string=style(parts))])
    document.write_pdf(output)
    return len(document.pages)
