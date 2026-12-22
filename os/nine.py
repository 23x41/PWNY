#!/usr/bin/env python3
"""Nine systems at once: PwnSlopSy, CATG64 and InvisOS, each as the host of the other two.

    python3 os/nine.py CATG64 INVISOS               three windows, until Ctrl+C or all are closed
    python3 os/nine.py CATG64 INVISOS --test 10     no windows: ask all nine again and again for 10 minutes,
                                                    and let each ping the others before and after that

CATG64 and INVISOS are the folders of those two projects. The images are made anew each time, in the folder
nine/ or the one after --folder, and nothing in the projects' own images changes. What the serial port of
each PC says is in nine/a/serial.log, nine/b/serial.log and nine/c/serial.log. All nine are in one network, in
which QEMU gives them their addresses. The cables of the second and third PC lead to the first one.

It needs QEMU, an AMD processor with nested virtualization, and 6 GB of free memory.
"""
import argparse
import importlib.util
import os
import re
import shutil
import signal
import socket
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
QEMU = "qemu-system-x86_64"
WIDTH, HEIGHT = 1024, 768       # of InvisOS's screen
ANSWER_TIME = 30                # seconds until a system counts as silent
PAUSE = 5                       # between two rounds of questions
TRIES = 3                       # a ping may get lost
ADDRESS = r"(\d+\.\d+\.\d+\.\d+)"
KEYS = {" ": "spc", "\n": "ret", "-": "minus", ".": "dot", "/": "slash"}
MARK = "made-by-nine.py"        # a file in the folder with the images: only such a folder is emptied


def run(*command, **options):
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **options)
    if done.returncode:
        sys.exit(f"{' '.join(command)}\n{done.stdout[-2000:]}")


def missing():
    """What this PC lacks, or None."""
    if not shutil.which(QEMU):
        return f"{QEMU} isn't installed"
    if not os.access("/dev/kvm", os.R_OK | os.W_OK):
        return "/dev/kvm can't be used"
    try:
        with open("/sys/module/kvm_amd/parameters/nested") as file:
            if file.read().strip() not in ("1", "Y"):
                return "nested virtualization is off"
    except OSError:
        return "the processor has no AMD-V, or kvm_amd isn't loaded"
    return None


# ---- The images ----

def make_images(folder, catg64, invisos):
    """Builds the three systems, and packs two for each host."""
    mark = os.path.join(folder, MARK)
    if os.path.isdir(folder) and os.listdir(folder) and not os.path.exists(mark):
        sys.exit(f"nine.py: {folder} has other files in it; it should be new or empty")
    os.makedirs(folder, exist_ok=True)
    open(mark, "w").close()
    made = os.path.join(folder, "made")
    shutil.rmtree(made, ignore_errors=True)
    os.makedirs(made)
    path = lambda name: os.path.join(made, name)

    def pwnslopsy():
        run("cargo", "run", "--quiet", "--", "--bare", "os/pwnslopsy.pwny", "-o", path("pwnslopsy.img"), cwd=ROOT)

    def catg():
        tool, apps = (sys.executable, "CATG64.py"), os.path.join("examples", "apps")
        programs = sorted(os.path.join(apps, name) for name in os.listdir(os.path.join(catg64, apps)) if name.endswith(".aa"))
        run(*tool, "build", "examples/kernel.aa", "-o", path("os.img"), cwd=catg64)
        run(*tool, "disk", *programs, f"{apps}/readme.txt", "-o", path("apps.img"), cwd=catg64)

    def invis():
        found = importlib.util.spec_from_file_location("box", os.path.join(invisos, "scripts", "box.py"))
        box = importlib.util.module_from_spec(found)
        found.loader.exec_module(box)
        box.build()
        os.rename(box.disk_with_accounts(made), path("root.img"))
        run(sys.executable, "scripts/box_disk.py", "target/box/x86_64-unknown-linux-gnu/release/invis-box",
            "build/kernel.i", path("boot.img"), f"{WIDTH}x{HEIGHT}", cwd=invisos)

    with ThreadPoolExecutor() as pool:
        for job in [pool.submit(work) for work in (pwnslopsy, catg, invis)]:
            job.result()
    guests = {"pwnslopsy": "pwnslopsy:128=" + path("pwnslopsy.img"),
              "catg64": f"catg64:512={path('os.img')},{path('apps.img')}",
              "invisos": f"invisos:128={path('boot.img')},{path('root.img')}"}
    for kind in STACKS:
        home = os.path.join(folder, kind.letter)
        shutil.rmtree(home, ignore_errors=True)
        os.makedirs(home)
        for name in kind.disks:
            run("cp", "--sparse=always", path(name), home)
        run(sys.executable, os.path.join(ROOT, "os", "pack.py"), os.path.join(home, "guests.img"),
            *(guests[name] for name in kind.guests))


# ---- One PC with a host and two guests ----

class Stack:
    """`shown` is who has the screen and the keyboard: 0 for the host, 1 and 2 for the guests."""

    def __init__(self, folder, windows):
        self.home, self.shown, self.mark, self.times = os.path.join(folder, self.letter), 0, 0, {}
        self.addresses = []             # of the host and its guests
        disks = [(name, i) for i, name in enumerate(self.disks)] + [("guests.img", self.guests_at)]
        drives = [part for name, i in disks for part in ("-drive", f"file={name},format=raw,if=ide,index={i}")]
        self.process = subprocess.Popen(
            [QEMU, "-name", f"{self.letter}: {self.host}", "-enable-kvm", "-cpu", "host", "-m", "2G",
             *self.cable(folder), "-rtc", "base=utc", "-serial", "file:serial.log",
             "-monitor", "unix:monitor,server,nowait", *([] if windows else ["-display", "none"]), *drives],
            cwd=self.home, stdin=subprocess.DEVNULL)
        # The path of a socket has to be short, so it's named from the folder where we are.
        self.monitor = socket.socket(socket.AF_UNIX)
        for _ in range(200):
            try:
                self.monitor.connect(os.path.relpath(os.path.join(self.home, "monitor")))
                break
            except OSError:
                time.sleep(0.05)
        self.monitor.settimeout(10)
        self.tell()

    def cable(self, folder):
        """The card, and where its cable leads. The first PC has a hub: the network that QEMU makes, the other two PCs and
        its own card are all connected to it."""
        card = ["-device", f"e1000,netdev=card,mac=52:54:00:12:34:{0x56 + 'abc'.index(self.letter):x}"]
        if self.letter != "a":
            end = os.path.join(folder, "a", self.letter)
            for _ in range(200):
                if os.path.exists(end):
                    break
                time.sleep(0.05)
            return ["-netdev", f"stream,id=card,server=off,addr.type=unix,addr.path=../a/{self.letter}", *card]
        hub = ["-netdev", "user,id=out", "-netdev", "hubport,id=card,hubid=0"]
        for name in ("b", "c"):
            hub += ["-netdev", f"stream,id={name},server=on,addr.type=unix,addr.path={name}"]
        for name in ("out", "b", "c"):
            hub += ["-netdev", f"hubport,id=hub-{name},hubid=0,netdev={name}"]
        return hub + card

    def close(self):
        self.monitor.close()
        self.process.kill()
        self.process.wait()

    def tell(self, command=None):
        if command:
            self.monitor.sendall(command.encode() + b"\n")
        got = b""
        while not got.endswith(b"(qemu) "):
            more = self.monitor.recv(65536)
            if not more:
                raise TimeoutError("the PC was turned off")
            got += more

    def text(self):
        try:
            with open(os.path.join(self.home, "serial.log"), "rb") as file:
                said = file.read().decode(errors="replace").replace("\r", "")
        except FileNotFoundError:
            return ""
        return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", said)

    def heard(self, who):
        """What the host or a guest said since the last question. A guest's line may come after something that the host
        has begun to write, and hosts may cut it in two, so the pieces are joined again."""
        mine, theirs = [], []
        for line in self.text()[self.mark:].split("\n"):
            before, name, after = re.fullmatch(rf"(.*?)(?:\[({'|'.join(self.guests)})\] (.*))?", line).groups()
            mine.append(before)
            if name == who:
                theirs.append(after)
        return "\n".join(mine) if who == self.host else "".join(theirs)

    def hear(self, who, wanted, seconds=ANSWER_TIME, times=1):
        end = time.monotonic() + seconds
        while True:
            found = re.findall(wanted, self.heard(who))
            if len(found) >= times:
                return found[-1]
            if time.monotonic() > end or self.process.poll() is not None:
                raise TimeoutError(f"{who} didn't say {wanted!r}. The last lines:\n{self.text()[-1500:]}")
            time.sleep(0.02)

    def ask(self, who, line, wanted, seconds=ANSWER_TIME, times=1):
        self.mark = len(self.text())
        for letter in line + "\n":
            key = f"shift-{letter.lower()}" if letter.isupper() else KEYS.get(letter, letter)
            self.tell(f"sendkey {key} 10")
            time.sleep(0.025)
        return self.hear(who, wanted, seconds, times)

    def show(self, place):
        if place != self.shown:
            self.tell(f"sendkey alt-f{place + 1}")
            self.shown = place
            time.sleep(0.5)

    def mouse(self, *moves):
        for x, y, buttons in moves:
            self.tell(f"mouse_move {x} {y}")
            self.tell(f"mouse_button {buttons}")
            time.sleep(0.05)

    def sign_in(self, who):
        """InvisOS begins with a graphical login. "text login" is at the bottom, left of the middle."""
        right = WIDTH // 2 - 76
        for _ in range(20):
            self.mark = len(self.text())
            self.mouse(*[(-100, 100, 0)] * 17, *[(100, 0, 0)] * (right // 100), (right % 100, -27, 0), (0, 0, 1), (0, 0, 0))
            try:
                self.hear(who, "login: ", 2)
                break
            except TimeoutError:
                pass
        self.ask(who, "root", "Password: ")
        self.ask(who, "rootpass", r"\$ ")

    def greet(self, who):
        """Waits until a guest that was just started can be typed at."""
        if who == "invisos":
            self.hear(who, "is the root file system")
            self.sign_in(who)
        else:
            self.hear(who, {"catg64": "catg", "pwnslopsy": "pwny> "}[who])

    def question(self, who):
        """Asks for something that only a system that still works can say."""
        if who == "catg64":
            self.ask(who, "cat readme.txt", "Type a program's name to run it")
        elif who == "pwnslopsy":
            now = int(self.ask(who, "time", r"(\d+)[.\d]* seconds since the start"))
            if now < self.times.get(who, 0):
                raise TimeoutError(f"{who} started again: its clock went from {self.times[who]} back to {now}")
            self.times[who] = now
        else:
            self.times[who] = self.times.get(who, 0) + 1
            word = f"alive-{self.times[who]}"
            self.ask(who, f"echo {word}", rf"{word}(?!\d)", times=2)     # as it was typed, and the answer

    def ask_host(self):
        self.question(self.host)

    # ---- The network ----

    def find_addresses(self):
        for place, who in enumerate((self.host, *self.guests)):
            self.show(place)
            self.addresses.append(self.find_address(who))
        self.show(0)

    def find_address(self, who):
        for _ in range(10):
            try:
                if who == "catg64":         # it asks for its address when it first needs one
                    return self.ask(who, "ping 10.0.2.2 1", f"ip {ADDRESS}/", 15)
                found = self.ask(who, self.command(who, "net"), f"address {ADDRESS}|(no address|network card\\n)", 5)
                if found[0]:
                    return found[0]
            except TimeoutError:
                pass
            time.sleep(1)
        raise TimeoutError(f"{who} gets no address")

    def command(self, who, line):
        return line

    def ping(self, who, address):
        """Whether it got an answer"""
        line, answer = {"catg64": (f"ping {address} 1", r"(\d+) received"),
                        "pwnslopsy": (f"ping {address}", rf"{re.escape(address)} (answers after|doesn't answer|.*no answer)"),
                        "invisos": (f"ping -n 1 {address}", r"(\d+) of 1 answered")}[who]
        got = self.ask(who, self.command(who, line), answer)
        if who == "pwnslopsy":
            self.hear(who, "pwny> ")        # it asks four times
        return got in ("1", "answers after")

    def ping_all(self, everybody):
        """Each of the three asks all the others. `everybody` has the three addresses of each PC."""
        count = 0
        for place, who in enumerate((self.host, *self.guests)):
            self.show(place)
            for letter, addresses in everybody.items():
                for there, address in enumerate(addresses):
                    mine = letter == self.letter
                    # Guests of CATG64 stand still while its shell waits for an answer, so it can't ask them.
                    if mine and (there == place or self.host == "catg64" and place == 0):
                        continue
                    if not any(self.ping(who, address) for _ in range(TRIES)):
                        raise TimeoutError(f"{who} gets no answer from {address}, which is {letter}'s {there}")
                    count += 1
        self.show(0)
        return count

    def leave_to_person(self):
        """All have started, and somebody can use the window now."""
        self.show(0)

    def round(self):
        """Asks all three, and says how many seconds each took."""
        took = {}
        for place, who in enumerate((self.host, *self.guests)):
            self.show(place)
            start = time.monotonic()
            self.question(who) if place else self.ask_host()
            took[who] = time.monotonic() - start
        self.show(0)
        return took


class A(Stack):
    letter, host, guests, disks, guests_at = "a", "pwnslopsy", ("catg64", "invisos"), ("pwnslopsy.img",), 1

    def begin(self):
        self.hear(self.host, "pwny> ")
        # On its desktop, keys go to the window in front, which may be a guest's.
        self.ask(self.host, "text", "text\npwny> ")
        for place, who in enumerate(self.guests, 1):
            self.show(0)
            self.ask(self.host, f"start {who}", "start")
            self.shown = place
            self.greet(who)

    def leave_to_person(self):
        super().leave_to_person()
        self.ask(self.host, "desktop", "desktop\npwny> ")


class B(Stack):
    letter, host, guests, disks, guests_at = "b", "catg64", ("invisos", "pwnslopsy"), ("os.img", "apps.img"), 2

    def begin(self):
        self.hear(self.host, "catg")
        for place, who in enumerate(self.guests, 1):
            self.show(0)
            self.ask(self.host, f"vm start {who}", "Alt.F1 comes back")
            self.show(place)
            self.greet(who)


class C(Stack):
    letter, host, guests, disks, guests_at = "c", "invisos", ("catg64", "pwnslopsy"), ("boot.img", "root.img"), 2

    def begin(self):
        self.sign_in(self.host)
        self.ask(self.host, "possess", "possess> ")
        for who in self.guests:
            self.ask(self.host, f"start {who}", "possess> ")
            self.greet(who)

    def show(self, place):
        # At the prompt of possess, Alt and the function keys do nothing.
        if place and not self.shown:
            self.ask(self.host, f"show {self.guests[place - 1]}", "show")
            self.shown = place
            time.sleep(0.5)
        else:
            super().show(place)

    def command(self, who, line):
        # Its shell waits for possess, which can run programs too.
        return f"run {line}" if who == self.host else line

    def ask_host(self):
        # possess is a program of InvisOS, and has its console.
        self.ask(self.host, "guests", r"catg64, 512 MiB: on, [^\n]*\npwnslopsy, 128 MiB: on, ")


STACKS = (A, B, C)


# ---- All three ----

def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("catg64")
    parser.add_argument("invisos")
    parser.add_argument("--folder", default=os.path.join(ROOT, "nine"))
    parser.add_argument("--test", type=float, metavar="MINUTES")
    given = parser.parse_args()
    why = missing()
    if why:
        sys.exit(f"nine.py: {why}")
    folder, catg64, invisos = map(os.path.abspath, (given.folder, given.catg64, given.invisos))
    for place, file in ((catg64, "CATG64.py"), (invisos, "scripts/box.py")):
        if not os.path.exists(os.path.join(place, file)):
            sys.exit(f"nine.py: there is no {file} in {place}")
    print("building", flush=True)
    make_images(folder, catg64, invisos)
    say = threading.Lock()
    begun = time.monotonic()

    def tell(stack, text):
        with say:
            print(f"{time.monotonic() - begun:6.1f} s  {stack.letter}: {text}", flush=True)

    def work(kind):
        stack, slowest, rounds = None, {}, 0
        try:
            stack = kind(folder, given.test is None)
            running.append(stack)
            stack.begin()
            tell(stack, f"{stack.host} runs {' and '.join(stack.guests)}")
            if given.test is None:
                stack.leave_to_person()
                stack.process.wait()
                return True
            stack.find_addresses()
            everybody[stack.letter] = stack.addresses
            ready.wait(timeout=180)
            pings = stack.ping_all(everybody)
            tell(stack, f"{pings} pings to the others were answered")
            ready.wait(timeout=180)
            end = time.monotonic() + given.test * 60
            last = False
            while not last:
                last = time.monotonic() >= end      # so the last answers come after all of the time
                for who, seconds in stack.round().items():
                    slowest[who] = max(slowest.get(who, 0), seconds)
                rounds += 1
                if not last:
                    time.sleep(PAUSE)
            stack.ping_all(everybody)
            ready.wait(timeout=180)         # the others may still ask this one
            # The others would have lost their clock or their login.
            stack.mark = 0
            said = stack.text() if stack.host == "catg64" else stack.heard("catg64")
            begins = said.count("disk: CATG64FS")
            if begins != 1:
                raise TimeoutError(f"catg64 started {begins} times")
            tell(stack, f"ok, each answered {rounds} times and pinged the others again, the slowest after " +
                 ", ".join(f"{seconds:.1f} s ({who})" for who, seconds in slowest.items()))
            return True
        except (TimeoutError, OSError, threading.BrokenBarrierError) as error:
            if given.test is None and stack and stack.process.poll() is not None:
                return True             # somebody closed the window
            ready.abort()
            tell(stack or kind, f"FAILED after {rounds} rounds: {error or 'another one failed'}")
            return False
        finally:
            if stack:
                stack.close()

    # The stacks wait here for each other: when all nine are there, and each time all have pinged all.
    def together():
        if not told:
            told.append(True)
            every = [address for addresses in everybody.values() for address in addresses]
            print("all nine are on:", " ".join(f"{letter} {' '.join(everybody[letter])}" for letter in sorted(everybody)), flush=True)
            if len(set(every)) != 9:
                raise ValueError("two have the same address")

    everybody, told = {}, []
    ready = threading.Barrier(len(STACKS), action=together)
    stacks = [threading.Thread(target=lambda kind=kind: results.append(work(kind)), daemon=True) for kind in STACKS]
    results, running = [], []

    def stop(*_):
        raise KeyboardInterrupt

    signal.signal(signal.SIGTERM, stop)
    try:
        for stack in stacks:
            stack.start()
        if given.test is None:
            print("Alt+F1 shows the host, Alt+F2 and Alt+F3 its guests. In InvisOS, root's password is rootpass.\n"
                  "Leave the keyboard and the mouse alone until all have started.", flush=True)
        for stack in stacks:
            stack.join()
    except KeyboardInterrupt:
        for stack in running:
            stack.process.kill()
        return 130
    return 0 if results and all(results) and len(results) == len(STACKS) else 1


if __name__ == "__main__":
    sys.exit(main())
