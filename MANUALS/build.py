#!/usr/bin/env python3
"""Builds MANUALS/PwnSlopSy-Manual.pdf.

    python3 MANUALS/build.py           run every example and write the PDF
    python3 MANUALS/build.py --check   only run the examples (needs no extra Python packages)
    python3 MANUALS/build.py --only 5,6 -o /tmp/draft.pdf   a quick draft of some chapters

Every Pwny program in the manual is compiled and run here, and its real output is what gets printed.
If a program doesn't do what its block says it should, the build stops.
"""

import argparse
import concurrent.futures
import html
import os
import re
import shlex
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PWNYC = Path(os.environ.get("PWNYC", ROOT / "target/debug/pwnyc"))
EDITION = "Edition 60"
DATE = "December 2026"

# Key, piece, chess symbol, value, title, what it covers, color, chapter files.
PARTS = [
    ("pawn", "Pawn", "♟", "1", "First moves",
     "Start here. Install the tools, write a program, read an error message, and take a short tour.",
     "#2a7d46", ["meet", "setup", "first", "tour"]),
    ("knight", "Knight", "♞", "3", "The language",
     "Numbers, variables, decisions, loops and functions: everything you need for most programs.",
     "#1d66a8", ["numbers", "variables", "operators", "control", "functions", "printing"]),
    ("bishop", "Bishop", "♝", "3", "Boards",
     "The type that makes Pwny different: a whole chessboard in a single number.",
     "#6a4bbd", ["boards", "moving"]),
    ("rook", "Rook", "♜", "5", "Building with data",
     "Arrays, pieces, queens (pointers), strings, and values worked out in advance.",
     "#a9520f", ["arrays", "pieces", "queens", "strings", "book"]),
    ("queen", "Queen", "♛", "9", "Real programs",
     "Recipes to copy, two complete programs explained, and how to find bugs.",
     "#b01f68", ["cookbook", "eight", "perft", "debugging"]),
    ("king", "King", "♚", "the game", "The machine",
     "Assembly, programs that start a PC by themselves, and PwnSlopSy itself.",
     "#7d6000", ["assembly", "bare", "hardware", "pwnslopsy"]),
    ("ref", "Scoresheet", "♙", "look it up", "Reference",
     "Every word, every message, tables, the grammar, answers to the exercises, and the index.",
     "#41525e", ["quick", "words", "command", "messages", "coming", "tables", "grammar",
                 "inside", "limits", "glossary", "answers", "about"]),
]

WIDEST = 86  # letters that fit on one line of a code block, or 82 next to line numbers


class Problem(Exception):
    """Something in the manual is wrong. The message says what and where."""


# ---------------------------------------------------------------- reading the source

class Block:
    """A fenced block: ```kind args ... ```"""

    def __init__(self, where, info, text):
        self.where, self.text = where, text
        try:
            words = shlex.split(info)
        except ValueError as error:
            raise Problem(f"{where}: {error}: {info}")
        self.kind = words[0] if words else ""
        self.flags, self.options = [], {}
        for word in words[1:]:
            key, equals, value = word.partition("=")
            if equals:
                self.options[key] = value
            else:
                self.flags.append(key)
        self.result = None
        if self.get("file"):
            # Show a real file from the project, or with take=name just one of its functions.
            self.text = (ROOT / self.get("file")).read_text()
            if self.get("take"):
                found = re.search(rf"(?:^//[^\n]*\n)*^(?:play|piece) {self.get('take')}\b.*?^}}\n",
                                  self.text, re.M | re.S)
                if not found:
                    self.fail(f"{self.get('file')} has no {self.get('take')}")
                self.text = found[0]
                self.flags.append("part")

    def get(self, key, default=None):
        return self.options.get(key, default)

    def has(self, flag):
        return flag in self.flags

    def fail(self, message):
        raise Problem(f"{self.where}: {message}\n--- block ---\n{self.text}")


FENCE = re.compile(r"^```(\S[^\n]*)\n(.*?)^```$\n?", re.M | re.S)


class Chapter:
    def __init__(self, name, part):
        self.name, self.part = name, part
        self.path = HERE / "src" / f"{name}.md"
        source = self.path.read_text()
        self.blocks = []

        def take(match):
            line = source[: match.start()].count("\n") + 1
            self.blocks.append(Block(f"{self.path.name}:{line}", match[1], match[2]))
            return f"\n@@BLOCK{len(self.blocks) - 1}@@\n\n"

        self.body = FENCE.sub(take, source)
        if "```" in self.body:
            raise Problem(f"{self.path.name}: a ``` block is not closed or has no kind")


# ---------------------------------------------------------------- running examples

ENV = {**os.environ, "NO_COLOR": "1"}


def run(command, cwd, stdin=b"", timeout=20):
    done = subprocess.run(command, cwd=cwd, input=stdin, capture_output=True, timeout=timeout, env=ENV)
    return done.returncode, done.stdout.decode("utf-8", "replace"), done.stderr.decode("utf-8", "replace")


class Examples:
    def __init__(self, chapters):
        self.chapters = chapters
        self.shared = {}  # code that later blocks can build on, by id
        for block in self.all("pwny"):
            if block.get("id"):
                self.shared[block.get("id")] = block

    def all(self, kind):
        return [b for c in self.chapters for b in c.blocks if b.kind == kind]

    def source(self, block):
        """The complete program for a block, and how many hidden lines come first."""
        before = ""
        for name in filter(None, block.get("pre", "").split(",")):
            if name not in self.shared:
                block.fail(f"no earlier block has id={name}")
            before += self.source(self.shared[name])[0] + "\n"
        code = block.text
        if block.has("body"):
            before += "opening {\n"
            code += "}\n"
        return before + code, before.count("\n")

    def run_all(self):
        jobs = [(self.run_pwny, b) for b in self.all("pwny")]
        jobs += [(self.run_boards, b) for b in self.all("boards")]
        jobs += [(self.run_layout, b) for b in self.all("layout")]
        jobs += [(self.run_message, b) for b in self.all("message")]
        with concurrent.futures.ThreadPoolExecutor(max(2, (os.cpu_count() or 4) - 2)) as pool:
            for job in [pool.submit(function, block) for function, block in jobs]:
                job.result()
        self.run_shell()
        return len(jobs) + len(self.all("sh"))

    def compile(self, folder, name, source, *options):
        (folder / name).write_text(source)
        if "import " in source:
            shutil.copytree(ROOT / "examples/lib", folder / "lib", dirs_exist_ok=True)
            for inside in ("programs", "crypto"):
                shutil.copytree(ROOT / "os" / inside, folder / inside, dirs_exist_ok=True)
            for other in (ROOT / "os").glob("*.pwny"):
                shutil.copy(other, folder)
        return run([PWNYC, name, *options], folder)

    def run_pwny(self, block):
        if block.has("part"):
            return  # shown as a fragment; the blocks that build on it check it
        name = (block.flags and next((f for f in block.flags if f.endswith(".pwny")), None)) or "game.pwny"
        source, hidden = self.source(block)
        if block.get("pre") or block.has("body"):
            if block.has("fail") or block.has("resign") or block.has("warn"):
                block.fail("messages show line numbers, so use a whole program here")
        with tempfile.TemporaryDirectory(prefix="pwny-manual-") as folder:
            folder = Path(folder)
            if block.has("bare"):
                block.result = self.boot(block, folder, name, source)
                return
            if block.has("asm"):
                status, _, err = self.compile(folder, name, source, "-S")
                if status:
                    block.fail(err)
                block.result = {"asm": (folder / name).with_suffix(".asm").read_text()}
                return
            status, _, err = self.compile(folder, name, source)
            if block.has("fail"):
                if status == 0:
                    block.fail("this should not compile, but it does")
                block.result = {"message": err}
                return
            if status:
                block.fail(f"this should compile:\n{err}")
            if bool(err) != block.has("warn") and not block.has("loose"):
                block.fail(f"unexpected warnings, or none where `warn` promises them:\n{err}")
            result = {"message": err} if err and not block.has("loose") else {}
            if not block.has("build"):
                stdin = block.get("stdin", "").encode().decode("unicode_escape").encode()
                command = [f"./{Path(name).stem}", *shlex.split(block.get("args", ""))]
                status, out, err = run(command, folder, stdin)
                expected = 1 if block.has("resign") else int(block.get("exit", 0))
                if status != expected:
                    block.fail(f"exit status {status}, expected {expected}\n{out}{err}")
                if bool(err) != block.has("resign"):
                    block.fail(f"unexpected text on stderr, or none:\n{err}")
                result.update(out=out, err=err, status=status)
                want = block.get("want")
                if want is not None and want.replace("\\n", "\n") != out.strip():
                    block.fail(f"the text says {want!r}, the program printed {out!r}")
            block.result = result

    def boot(self, block, folder, name, source):
        """Starts a bare-metal program in QEMU, presses keys, and takes a picture of the screen."""
        status, _, err = self.compile(folder, name, source, "--bare")
        if status or err:
            block.fail(f"this should compile without warnings:\n{err}")
        image = (folder / name).with_suffix(".img")
        serial, monitor = folder / "serial", folder / "monitor"
        pc = subprocess.Popen(
            ["qemu-system-x86_64", "-cpu", "max", "-display", "none", "-no-reboot",
             "-drive", f"format=raw,file={image}", "-serial", f"file:{serial}",
             "-monitor", f"unix:{monitor},server,nowait", *shlex.split(block.get("qemu", ""))],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        try:
            def wait_for(text):
                """Waits until the text was sent to the serial port or is on the screen."""
                text = text.encode().decode("unicode_escape")
                end = time.time() + 10
                while time.time() < end:
                    if pc.poll() is not None:
                        block.fail(f"the virtual PC stopped: {pc.stderr.read().decode()}")
                    got = serial.read_bytes().decode("latin-1") if serial.exists() else ""
                    if text in got or (monitor.exists() and text in screen_text()):
                        return
                    time.sleep(0.05)
                block.fail(f"waited for {text!r}, but only got {got!r} and\n{screen_text()}")

            def screen_text():
                rows = re.findall(r"(?m)^[0-9a-f]+:(.*)$", order("xp /4000xb 0xb8000"))
                cells = re.findall(r"0x([0-9a-f]{2})", " ".join(rows))
                letters = "".join(chr(int(c, 16)) for c in cells[::2])
                return "\n".join(letters[i: i + 80] for i in range(0, len(letters), 80))

            def order(text):
                with socket.socket(socket.AF_UNIX) as link:
                    # The socket is there a moment before QEMU listens to it.
                    for _ in range(100):
                        if link.connect_ex(str(monitor)) == 0:
                            break
                        time.sleep(0.02)
                    link.settimeout(5)
                    while b"(qemu)" not in link.recv(4096):
                        pass
                    link.sendall(text.encode() + b"\n")
                    got = b""
                    while b"(qemu)" not in got:
                        got += link.recv(65536)
                    return got.decode("latin-1")

            def click(x, y):
                """Clicks at a place on PwnSlopSy's desktop. The mouse only knows how far it moves."""
                steps = [(-100, -80)] * 11
                steps += [(x * (i + 1) // 12 - x * i // 12, y * (i + 1) // 12 - y * i // 12) for i in range(12)]
                for right, down in steps:
                    order(f"mouse_move {right} {down}")
                    time.sleep(0.01)
                order("mouse_button 1")
                order("mouse_button 0")

            if block.get("keys"):
                wait_for(block.get("ready"))
                for key in block.get("keys").split(","):
                    if key.startswith("@"):
                        click(*map(int, key[1:].split(":")))
                    else:
                        order(f"sendkey {key}")
                    time.sleep(0.15)
            if block.has("stops"):
                # The program turns the machine off itself.
                pc.wait(timeout=10)
                out = serial.read_bytes().decode("latin-1")
                if block.get("until") not in out:
                    block.fail(f"it stopped after printing {out!r}")
                return {"out": out}
            wait_for(block.get("until"))
            time.sleep(0.2)
            out = serial.read_bytes().decode("latin-1")
            result = {"out": out}
            if block.get("shot"):
                order(f"screendump {folder / 'screen.ppm'}")
                end = time.time() + 5
                while not (folder / "screen.ppm").exists() and time.time() < end:
                    time.sleep(0.05)
                time.sleep(0.2)
                result["shot"] = (folder / "screen.ppm").read_bytes()
            return result
        finally:
            pc.kill()
            pc.communicate()

    def run_boards(self, block):
        """Draws boards from the bits a real program computes. Lines are `caption | expression`."""
        rows = [[cell.strip() for cell in line.split("|", 1)] for line in block.text.strip().splitlines()]
        before = "".join(self.source(self.shared[n])[0] for n in block.get("pre", "").split(",") if n)
        body = "".join(
            f"    board v{i} = {row[1]};\n    show_bits(v{i});\n" for i, row in enumerate(rows))
        source = before + """
play show_bits(board b) {
    white bishop i = 0;
    perpetual (i < 64) {
        check (underpromote i to black pawn in b) { print("1"); } else { print("0"); }
        i = i + 1;
    }
    print("\\n");
}
opening {
""" + body + "}\n"
        with tempfile.TemporaryDirectory(prefix="pwny-manual-") as folder:
            folder = Path(folder)
            status, _, err = self.compile(folder, "boards.pwny", source)
            if status or err:
                block.fail(err)
            status, out, err = run(["./boards"], folder)
            if status:
                block.fail(err)
        lines = out.split()
        block.result = [(row[0], row[1], {i for i, c in enumerate(bits) if c == "1"})
                        for row, bits in zip(rows, lines)]

    def run_layout(self, block):
        """Asks a real program where each field of a piece is stored. Lines are `field size note`."""
        name = block.get("piece")
        rows = [line.split(None, 2) for line in block.text.strip().splitlines()]
        before = "".join(self.source(self.shared[n])[0] for n in block.get("pre", "").split(",") if n)
        address = "underpromote &{} to black rook"
        prints = "".join(
            f"    print_int(underpromote ({address.format(f'two[0].{row[0]}')}) - start to white rook);"
            ' print(" ");\n' for row in rows)
        source = before + f"""
opening {{
    {name}[2] two = [{block.get('value')}; 2];
    black rook start = {address.format('two[0]')};
    black rook next = {address.format('two[1]')};
{prints}    print_int(underpromote next - start to white rook);
}}
"""
        with tempfile.TemporaryDirectory(prefix="pwny-manual-") as folder:
            folder = Path(folder)
            status, _, err = self.compile(folder, "layout.pwny", source)
            if status or err:
                block.fail(err + source)
            _, out, _ = run(["./layout"], folder)
        *offsets, size = map(int, out.split())
        block.result = {"size": size, "fields": [
            (row[0], offset, int(row[1]), row[2] if len(row) > 2 else "")
            for row, offset in zip(rows, offsets)]}

    def run_message(self, block):
        """Checks that a program really produces the message the manual explains."""
        fields = {}
        for line in block.text.strip().splitlines():
            key, _, value = line.partition(": ")
            fields[key] = value
        code = fields["code"].replace("\\n ", "\n")
        if block.has("deep"):
            code = code.replace("DEEP", "(" * 1001 + "1" + ")" * 1001)
        source = code if block.has("whole") else f"opening {{\n{code}\n}}\n"
        options = ["--bare"] if block.has("bare") else []
        with tempfile.TemporaryDirectory(prefix="pwny-manual-") as folder:
            folder = Path(folder)
            status, _, err = self.compile(folder, "game.pwny", source, *options)
            if block.has("resign"):
                if status:
                    block.fail(err)
                status, _, err = run(["./game"], folder)
                seen = [line.split(": ", 2)[-1] for line in err.splitlines()]
            else:
                mark = "?! dubious: " if block.has("warn") else "?? blunder: "
                seen = [line[len(mark):] for line in err.splitlines() if line.startswith(mark)]
                if bool(status) == block.has("warn"):
                    block.fail(f"exit status {status}\n{err}")
            if fields["says"] not in seen:
                block.fail(f"expected the message {fields['says']!r}, got:\n{err}")
            if "hint" in fields and f"! {fields['hint']}" not in err:
                block.fail(f"expected the hint {fields['hint']!r}, got:\n{err}")
        block.result = fields

    def run_shell(self):
        """Runs `$ command` lines for real, in one folder that lasts for the whole manual."""
        with tempfile.TemporaryDirectory(prefix="pwny-manual-") as folder:
            folder = Path(folder)
            shutil.copytree(ROOT / "examples", folder / "examples",
                            ignore=lambda d, names: [n for n in names if not n.endswith(".pwny")])
            (folder / "bin").mkdir()
            (folder / "bin/pwnyc").symlink_to(PWNYC)
            for block in self.all("pwny"):
                if block.has("save"):
                    name = next(f for f in block.flags if f.endswith(".pwny"))
                    (folder / name).write_text(self.source(block)[0])
            for block in self.all("sh"):
                if block.has("norun"):
                    block.result = [(line, "") for line in block.text.splitlines()]
                    continue
                commands = []
                for line in block.text.splitlines():
                    if not line.startswith("$ "):
                        block.fail("write only commands here; the build fills in their output")
                    commands.append(line[2:])
                script = "".join(f"{c}\n__s=$?; printf '\\n@@MARK@@'; (exit $__s)\n" for c in commands)
                env = {**ENV, "PATH": f"{folder / 'bin'}:{os.environ['PATH']}"}
                done = subprocess.run(["bash", "-c", script], cwd=folder, env=env, timeout=60,
                                      stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                      stderr=subprocess.STDOUT)
                parts = done.stdout.decode("utf-8", "replace").split("\n@@MARK@@")
                if len(parts) != len(commands) + 1:
                    block.fail(f"a command ended the session early:\n{parts}")
                if block.has("ok") and done.returncode:
                    block.fail(f"exit status {done.returncode}\n{parts}")
                block.result = [(f"$ {c}", out) for c, out in zip(commands, parts)]


def check_messages(examples):
    """Every message in the compiler's source must appear in the manual."""
    shown = [b.result["says"] for b in examples.all("message")]
    missing = []
    for name in ("source", "lexer", "parser", "ir"):
        source = (ROOT / f"src/{name}.rs").read_text()
        source = re.sub(r"//[^\n]*", "", source)
        found = re.findall(r'Diag::(?:blunder|dubious)\((?:(?!\.hint|\.see)[^;])*?"((?:[^"\\]|\\.)*)"', source)
        found += re.findall(r'let message =\s*(?:format!\()?\s*"((?:[^"\\]|\\.)*)"', source)
        found += re.findall(r'self\.require\([^;]*?"((?:[^"\\]|\\.)*)"', source)
        for text in found:
            text = re.sub(r"\\(.)", r"\1", text)
            pattern = ".+".join(re.escape(p) for p in re.split(r"\{[^}]*\}", text))
            if not any(re.fullmatch(pattern, s) for s in shown):
                missing.append(f"{name}.rs: {text}")
    if missing:
        raise Problem("messages.md doesn't explain these messages:\n  " + "\n  ".join(dict.fromkeys(missing)))


def check_words():
    """Every reserved word, and every word the compiler translates, must appear in the manual."""
    parser = (ROOT / "src/parser.rs").read_text()
    reserved = re.findall(r'"(\w+)"', parser[parser.index("const RESERVED"):].split("];")[0])
    words = (HERE / "src/words.md").read_text()
    missing = [f"words.md: {w}" for w in reserved if f"`{w}`" not in words]
    if f"These {len(reserved)} words" not in words:
        missing.append(f"words.md: there are {len(reserved)} reserved words")
    diag = (ROOT / "src/diag.rs").read_text()
    rows = (HERE / "src/coming.md").read_text().splitlines()
    body = diag[diag.index("pub fn translate"):].split("_ =>")[0]
    for known, pwny in re.findall(r'((?:"\w+"[ |]*)+)=> "([^"]+)"', body):
        for word in re.findall(r"\w+", known):
            if not any(f"`{word}`" in row and f"`{pwny}`" in row for row in rows):
                missing.append(f"coming.md: {word} is {pwny}")
    if missing:
        raise Problem("these words are missing:\n  " + "\n  ".join(missing))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("--check", action="store_true", help="only run the examples")
    parser.add_argument("--only", help="build only these chapter numbers, for a quick draft")
    parser.add_argument("-o", "--output", default=HERE / "PwnSlopSy-Manual.pdf", type=Path)
    options = parser.parse_args()
    if not PWNYC.exists():
        sys.exit("build the compiler first: cargo build")

    started = time.time()
    try:
        chapters = [Chapter(name, part) for part in PARTS for name in part[7]]
    except Problem as problem:
        sys.exit(str(problem))
    numbers = {c.name: i for i, c in enumerate(chapters, 1)}
    wanted = chapters
    if options.only:
        chosen = {int(n) for n in options.only.split(",")}
        wanted = [c for c in chapters if numbers[c.name] in chosen]
    examples = Examples(chapters)
    ran = wanted if options.only else chapters
    examples.chapters = ran
    try:
        count = examples.run_all()
        if not options.only:
            check_messages(examples)
            check_words()
    except Problem as problem:
        sys.exit(str(problem))
    print(f"{count} examples work ({time.time() - started:.0f}s)")
    if options.check:
        return
    sys.path.insert(0, str(HERE))
    import render
    started = time.time()
    try:
        pages = render.write_pdf(PARTS, chapters, wanted, numbers, options.output, EDITION, DATE)
    except Problem as problem:
        sys.exit(str(problem))
    print(f"wrote {options.output} ({pages} pages, {time.time() - started:.0f}s)")


if __name__ == "__main__":
    # render.py imports this file by name, so make that the same module.
    sys.modules["build"] = sys.modules["__main__"]
    main()
