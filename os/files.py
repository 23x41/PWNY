#!/usr/bin/env python3
"""Makes and reads disks with files for PwnSlopSy.

    python3 os/files.py make files.img 64             an empty disk of 64 MiB
    python3 os/files.py make files.img 64 FOLDER      with everything that is in a folder
    python3 os/files.py list files.img                what is on it
    python3 os/files.py get files.img /notes.txt      copies a file or a folder from the disk to here
    python3 os/files.py get files.img / FOLDER        or to somewhere else
    python3 os/files.py check files.img               looks for mistakes

The PC that uses the disk has to be off. If it stopped in the middle of a change, `list`, `get` and `check` show the disk
as PwnSlopSy will see it, and leave the image as it is. `os/files.pwny` explains how the disk is laid out.
"""
import argparse
import datetime
import hashlib
import os
import struct
import sys
import time

BLOCK = 4096
FREE, FILE, FOLDER, UNFINISHED = range(4)
ROOT = 1
NODE = struct.Struct("<QQQQ12III40x")
ENTRY = struct.Struct("<I60s")


class Damaged(Exception):
    pass


class Layout:
    """Where everything is. It only depends on the number of blocks."""

    def __init__(self, blocks):
        self.blocks = blocks
        self.journal = min(blocks // 16, 64)
        self.boards = 3 + self.journal
        self.nodes = self.boards + -(-blocks // 32768)
        self.node_count = min(max(blocks // 8 // 32 * 32, 64), 65536)
        self.data = self.nodes + self.node_count // 32


def start_of(blocks):
    numbers = b"PWNYFILE" + struct.pack("<QQ", 1, blocks)
    return numbers + hashlib.sha256(numbers).digest()


def good_name(name):
    return 0 < len(name) < 60 and name not in (b".", b"..") and all(b >= 32 and b not in (47, 127) for b in name)


class Disk:
    """A disk that is only read."""

    def __init__(self, path):
        self.file = open(path, "rb")
        self.changes = {}
        start = self.block(0)
        blocks = struct.unpack_from("<Q", start, 16)[0]
        if start[:56] != start_of(blocks) or not 256 <= blocks <= 1 << 20:
            sys.exit(f"{path} isn't a disk with files")
        if os.path.getsize(path) < blocks * BLOCK:
            sys.exit(f"a part of {path} is missing")
        self.layout = Layout(blocks)
        self.replay()

    def block(self, number):
        if number in self.changes:
            return self.changes[number]
        self.file.seek(number * BLOCK)
        return self.file.read(BLOCK).ljust(BLOCK, b"\0")

    def replay(self):
        """What a crash has interrupted. It's only done in memory."""
        journal = self.block(2)
        amount = struct.unpack_from("<Q", journal, 8)[0]
        if journal[:8] != b"PWNYJRNL" or not 0 < amount <= self.layout.journal:
            return
        numbers = struct.unpack_from(f"<{amount}I", journal, 48)
        blocks = [self.block(3 + i) for i in range(amount)]
        whole = hashlib.sha256(journal[8:16] + journal[48:48 + amount * 4] + b"".join(blocks)).digest()
        if whole == journal[16:48] and all(n == 1 or self.layout.boards <= n < self.layout.blocks for n in numbers):
            self.changes = dict(zip(numbers, blocks))

    def node(self, number):
        if not 0 < number < self.layout.node_count:
            raise Damaged(f"there is no node {number}")
        block = self.block(self.layout.nodes + number // 32)
        kind, size, changed, birth, *places = NODE.unpack_from(block, number % 32 * NODE.size)
        return kind, size, changed, birth, places

    def numbers(self, places, size):
        """The blocks of a node, and the tables with their numbers."""
        amount = -(-size // BLOCK)
        if amount > self.layout.blocks:
            raise Damaged(f"{size} bytes can't be right")
        data, tables = list(places[:min(amount, 12)]), []

        def table(number):
            self.expect_data(number)
            tables.append(number)
            return struct.unpack("<1024I", self.block(number))

        if amount > 12:
            data += table(places[12])[:amount - 12]
        if amount > 1036:
            for number in table(places[13])[:-(-(amount - 1036) // 1024)]:
                data += table(number)[:amount - len(data)]
        for number in data:
            self.expect_data(number)
        return data, tables

    def expect_data(self, number):
        if not self.layout.data <= number < self.layout.blocks:
            raise Damaged(f"block {number} is outside the data")

    def read(self, number):
        _, size, _, _, places = self.node(number)
        left = size
        for block in self.numbers(places, size)[0]:
            yield self.block(block)[:left]
            left -= BLOCK

    def entries(self, number):
        for block in self.read(number):
            for at in range(0, BLOCK, ENTRY.size):
                node, name = ENTRY.unpack_from(block, at)
                if node:
                    name = name.split(b"\0")[0] if b"\0" in name else name
                    if not good_name(name):
                        raise Damaged(f"{name!r} can't be a name")
                    yield name, node

    def find(self, path):
        number = ROOT
        for name in filter(None, os.fsencode(path).split(b"/")):
            if self.node(number)[0] != FOLDER:
                sys.exit(f"there is no {path} on the disk")
            number = dict(self.entries(number)).get(name)
            if number is None:
                sys.exit(f"there is no {path} on the disk")
        return number

    def walk(self, number=ROOT, path=b"", depth=0):
        """Everything in a folder: its path, its kind, its size, when it was changed, and its node."""
        if depth > 200:
            raise Damaged("a folder is inside itself")
        for name, inside in sorted(self.entries(number)):
            kind, size, changed, _, _ = self.node(inside)
            yield path + b"/" + name, kind, size, changed, inside
            if kind == FOLDER:
                yield from self.walk(inside, path + b"/" + name, depth + 1)


def show_list(disk):
    for path, kind, size, changed, _ in disk.walk():
        date = datetime.datetime.fromtimestamp(changed, datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
        size = "folder" if kind == FOLDER else size
        print(f"{size:>12}  {date}  {os.fsdecode(path)}{'/' if kind == FOLDER else ''}")


def get(disk, path, target):
    number = disk.find(path)
    if disk.node(number)[0] == FILE:
        target = target or os.path.basename(path)
        if os.path.isdir(target):
            target = os.path.join(target, os.path.basename(path))
        copies = [(target, number)]
    else:
        target = target or os.path.basename(path.rstrip("/")) or "."
        os.makedirs(target, exist_ok=True)
        copies = []
        for inside, kind, _, _, node in disk.walk(number):
            # Names on the disk have no `/` and are never `..`, so this stays in the folder.
            here = os.path.join(target, os.fsdecode(inside[1:]))
            if kind == FOLDER:
                os.makedirs(here, exist_ok=True)
            else:
                copies.append((here, node))
    for here, _ in copies:
        if os.path.lexists(here):
            sys.exit(f"{here} is already here, and stays as it is")
    for here, node in copies:
        with open(here, "xb") as out:
            out.writelines(disk.read(node))
    print(f"copied {len(copies)} file{'s' * (len(copies) != 1)} to {target}")


def check(disk):
    """Every block and node has to be used once or be free. Files that a crash left unfinished are no mistake."""
    layout, mistakes, owner, nodes = disk.layout, [], {}, set()
    state = disk.block(1)
    if state[:8] != b"PWNYTATE":
        mistakes.append("the state is damaged")
    unfinished = [n for n in struct.unpack_from("<16I", state, 16) if n]

    def use(number, what, kinds):
        if number in nodes:
            raise Damaged(f"{what} shares its node with something else")
        nodes.add(number)
        kind, size, _, _, places = disk.node(number)
        if kind not in kinds or kind == FOLDER and size % BLOCK:
            raise Damaged(f"{what} has a damaged node")
        for block in sum(disk.numbers(places, size), []):
            if block in owner:
                mistakes.append(f"{what} and {owner[block]} share block {block}")
            owner[block] = what

    try:
        use(ROOT, "/", {FOLDER})
        for path, _, _, _, number in disk.walk():
            use(number, os.fsdecode(path), {FILE, FOLDER})
        for number in unfinished:
            use(number, "an unfinished file", {UNFINISHED})
    except Damaged as problem:
        mistakes.append(str(problem))
    if not mistakes:
        for number in range(1, layout.node_count):
            if (disk.node(number)[0] != FREE) != (number in nodes):
                mistakes.append(f"node {number} is lost")
        boards = b"".join(disk.block(layout.boards + i) for i in range(layout.nodes - layout.boards))
        for block in range(len(boards) * 8):
            free = boards[block // 8] >> block % 8 & 1
            if free != (layout.data <= block < layout.blocks and block not in owner):
                mistakes.append(f"block {block} is {'free and used' if free else 'lost'}")
    if mistakes:
        sys.exit("\n".join(mistakes[:20]))
    free = layout.blocks - layout.data - len(owner)
    print(f"no mistakes: {len(nodes) - 1} files and folders, {free * BLOCK >> 20} of {layout.blocks * BLOCK >> 20} MiB are free")


class NewDisk:
    """Writes a disk from front to back."""

    def __init__(self, out, blocks):
        self.out, self.layout = out, Layout(blocks)
        self.next, self.nodes = self.layout.data, {}

    def put(self, block, data):
        self.out.seek(block * BLOCK)
        self.out.write(data)

    def add(self, data):
        if self.next == self.layout.blocks:
            sys.exit("the disk is too small for all of this")
        self.put(self.next, data)
        self.next += 1
        return self.next - 1

    def add_table(self, numbers):
        return self.add(struct.pack(f"<{len(numbers)}I", *numbers).ljust(BLOCK, b"\0"))

    def add_node(self, number, kind, blocks, changed):
        size, data = 0, []
        for block in blocks:
            size += len(block)
            data.append(self.add(block.ljust(BLOCK, b"\0")))
        places = data[:12] + [0] * (14 - len(data[:12]))
        if len(data) > 12:
            places[12] = self.add_table(data[12:1036])
        if len(data) > 1036:
            places[13] = self.add_table([self.add_table(data[i:i + 1024]) for i in range(1036, len(data), 1024)])
        self.nodes[number] = NODE.pack(kind, size, max(int(changed), 0), number, *places)

    def new_number(self):
        number = max(self.nodes, default=ROOT) + 1
        if number >= self.layout.node_count:
            sys.exit("the disk is too small for this many files")
        self.nodes[number] = b""
        return number

    def add_folder(self, number, folder):
        entries = []
        for item in sorted(os.scandir(folder), key=lambda item: item.name) if folder else []:
            name = os.fsencode(item.name)
            is_folder, is_file = item.is_dir(follow_symlinks=False), item.is_file(follow_symlinks=False)
            if not is_folder and not is_file:
                print(f"left out {item.path}: it's neither a file nor a folder")
                continue
            if not good_name(name):
                sys.exit(f"{item.path}: PwnSlopSy's names have at most 59 bytes, and nothing invisible in them")
            inside = self.new_number()
            if is_folder:
                self.add_folder(inside, item.path)
            else:
                with open(item.path, "rb") as file:
                    self.add_node(inside, FILE, iter(lambda: file.read(BLOCK), b""), item.stat().st_mtime)
            entries.append(ENTRY.pack(inside, name))
        blocks = [b"".join(entries[i:i + 64]).ljust(BLOCK, b"\0") for i in range(0, len(entries), 64)]
        self.add_node(number, FOLDER, blocks, os.stat(folder).st_mtime if folder else time.time())

    def finish(self):
        layout = self.layout
        table = bytearray(layout.node_count * NODE.size)
        for number, node in self.nodes.items():
            table[number * NODE.size:(number + 1) * NODE.size] = node
        self.put(layout.nodes, table)
        free = (1 << layout.blocks) - (1 << self.next)
        self.put(layout.boards, free.to_bytes((layout.nodes - layout.boards) * BLOCK, "little"))
        self.put(1, b"PWNYTATE" + struct.pack("<Q", max(self.nodes)))
        self.put(0, start_of(layout.blocks))


def make(path, size, folder):
    if not 1 <= size <= 4096:
        sys.exit("a disk can have 1 to 4096 MiB")
    if folder and not os.path.isdir(folder):
        sys.exit(f"{folder} isn't a folder")
    unfinished = path + ".new"
    try:
        # Never over an existing disk, which may have somebody's files
        with open(path, "xb"):
            pass
    except FileExistsError:
        sys.exit(f"{path} is already there. Move or remove it first, if you don't need it")
    done = False
    try:
        with open(unfinished, "wb") as out:
            out.truncate(size << 20)
            disk = NewDisk(out, size << 8)
            disk.nodes[ROOT] = b""
            disk.add_folder(ROOT, folder)
            disk.finish()
        os.replace(unfinished, path)
        done = True
    finally:
        if not done:
            for left in (unfinished, path):
                if os.path.exists(left):
                    os.remove(left)
    return len(disk.nodes) - 1


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("make", "list", "get", "check"):
        command = commands.add_parser(name)
        command.add_argument("image")
        if name == "make":
            command.add_argument("size", type=int, help="in MiB")
            command.add_argument("folder", nargs="?")
        if name == "get":
            command.add_argument("path")
            command.add_argument("target", nargs="?")
    options = parser.parse_args()
    try:
        if options.command == "make":
            amount = make(options.image, options.size, options.folder)
            print(f"made {options.image} with {options.size} MiB, and {amount} files and folders")
        elif options.command == "list":
            show_list(Disk(options.image))
        elif options.command == "get":
            get(Disk(options.image), options.path, options.target)
        else:
            check(Disk(options.image))
    except Damaged as problem:
        sys.exit(f"the disk is damaged: {problem}")
    except OSError as problem:
        sys.exit(str(problem))


if __name__ == "__main__":
    main()
