"""Compares os/cookies.pwny with Chromium. Needs `chromium` and `openssl`, so it isn't a part of `cargo test`.
Usage: chromium.py PROGRAM SEED CASES [FILE]   Into the file go the cases, with Chromium's answers, for jar.py. That's how random.txt was made.
PROGRAM is made from jar.pwny. A case is a walk from page to page of a few sites, and each page sets cookies. The server sees what Chromium sends."""
import http.server, json, os, random, ssl, subprocess, sys, tempfile, threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jar import ask

ENDS = ['com', 'com', 'co.uk', 'github.io', 'org', 'ide.kyoto.jp', 'foo.ck', 'nowhere', 'k12.ca.us', 'xn--p1ai']
# Chromium reads `3pm` and the year 1600 in another way than the RFC says, so those aren't in here.
DATES = ['Wed, 21 Oct 2037 07:28:00 GMT', 'Wed, 21 Oct 2020 07:28:00 GMT', 'Thu, 01-Jan-1970 00:00:00 GMT', '21 oct 37 7:28:0', '2037 Oct 21 07:28:00', 'Oct 7:28:00 21', '31 Feb 2020 00:00:00',
         '30 Feb 2037 00:00:00', '1 Jan 2020 24:00:00', '01 January 2019 00:00:00', 'Mon 3 Feb 99 1:1:1', '0', '', 'soon', '5 Mayday 70 10:10:10', '12 Mar 69 1:1:1']


def line(c, hosts):
    names = ['a', 'b', 'c', 'a', 'b', 'Long-Name', '', '__Secure-a', '__Host-b', '__host-c', ' a ', 'a b', 'path']
    name, value = c.choice(names), c.choice(['1', '2', '3', '', 'x y', '"q"', 'a=b', ' 5 ', '__Secure-z', 'caf\u00e9', 'x' * c.choice([10, 4090, 4095, 4096]), '<&>,', '\t8'])
    text = f'{name}={value}' if c.random() < .93 else c.choice(['alone', '=', '', '=nameless', ' ', 'a', '=__Host-x'])
    def maybe(chance, *parts):
        nonlocal text
        if c.random() < chance: text += c.choice([';', '; ', ';  ', ' ;']) + c.choice(parts)
    host = c.choice(hosts)
    maybe(.45, f'Domain={host}', f'domain=.{host}', f'Domain={host.split(".", 1)[1]}', f'DOMAIN = {host.upper()}', 'Domain=', 'Domain', f'Domain={host}.', f'Domain=x{host}', 'Domain=.')
    maybe(.45, 'Path=/', 'path=/a', 'Path=/a/', 'Path=/a/b', 'Path=a', 'Path', 'Path=', 'PATH=/A', 'Path=/a?x', 'Path=//')
    maybe(.35, 'Secure', 'secure', 'SECURE=no', 'Secured')
    maybe(.3, 'SameSite=Lax', 'SameSite=Strict', 'samesite=strict', 'SameSite=None', 'SameSite', 'SameSite=odd')
    maybe(.2, 'Max-Age=1000', 'Max-Age=0', 'max-age=-5', 'Max-Age=5x', 'Max-Age=', 'Max-Age=99999999999999999999', 'Max-Age=-', 'Max-Age= 7000 ')
    maybe(.25, *(f'Expires={d}' for d in DATES))
    maybe(.1, 'HttpOnly', 'Priority=High', 'x=y', '', 'Path=/b', 'Secure=', 'Expires="' + DATES[0] + '"')
    maybe(.05, 'Path=/' + 'p' * 1023, 'Path=/' + 'p' * 1024, 'Domain=' + 'd' * 1025)
    return text


USED = set()


def walk(c, number):
    sites = [f'w{number}.{c.choice(ENDS)}' for _ in range(2)]
    hosts = [p + s for s in sites for p in ('', 'a.', 'b.a.')]
    for end in {s.split('.', 1)[1] for s in sites}:
        # Cookies of an end itself would be there in the next walk, too.
        if c.random() < .5 and '.' in end and end not in USED: hosts.append(end); USED.add(end)
    steps = []
    here = c.choice(hosts)
    for _ in range(c.randint(8, 16)):
        if c.random() < .5: here = c.choice(hosts)
        elif c.random() < .5: here = c.choice([h for h in hosts if h.endswith(here.split('.', here.count('.') - 1 if here.count('.') > 1 else 0)[-1])] or hosts)
        address = f'{"https" if c.random() < .6 else "http"}://{here}' + c.choice(['/', '/', '/a', '/a/', '/a/b', '/a/b/c?x=/y/z', '/ab', '/A', '/a?b', '//', '/b/'])
        steps.append([address, [line(c, hosts) for _ in range(c.choice([0, 1, 1, 2, 3]))]])
    return steps


def ask_chromium(walks):
    """What Chromium sent at each step, or None"""
    heard, lock = [[None] * len(w) for w in walks], threading.Lock()
    flat = [(w, s) for w, steps in enumerate(walks) for s in range(len(steps))]
    done = threading.Event()
    place = [-1]
    class Server(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            with lock:
                address = f'{self.scheme}://{self.headers["Host"]}{self.requestline.split()[1]}'
                at = place[0] + 1
                if at < len(flat) and walks[flat[at][0]][flat[at][1]][0] == address: place[0] = at
                elif 'start.test' not in address: self.send_response(404); self.end_headers(); return
                self.send_response(200)
                self.send_header('Content-Type', 'text/html')
                self.send_header('Cache-Control', 'no-store')
                if 'start.test' not in address:
                    w, s = flat[at]
                    heard[w][s] = (self.headers.get('Cookie') or '').encode('latin-1').decode('utf-8', 'replace')
                    for text in walks[w][s][1]: self.wfile_header(text)
                self.end_headers()
                after = place[0] + 1
                if after == len(flat): done.set()
                else: self.wfile.write(f'<script>location.replace({json.dumps(walks[flat[after][0]][flat[after][1]][0])})</script>'.encode())
        def wfile_header(self, text): self._headers_buffer.append(b'Set-Cookie: ' + text.encode() + b'\r\n')
        def log_message(self, *_): pass
    class Hidden(Server): scheme = 'https'
    class Open(Server): scheme = 'http'
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        subprocess.run(['openssl', 'req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-keyout', folder + '/key', '-out', folder + '/cert', '-days', '9', '-subj', '/CN=x'], check=True, capture_output=True)
        servers = [http.server.ThreadingHTTPServer(('127.0.0.1', 0), kind) for kind in (Open, Hidden)]
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(folder + '/cert', folder + '/key')
        servers[1].socket = context.wrap_socket(servers[1].socket, server_side=True)
        for s in servers: s.handle_error = lambda *_: None
        for s in servers: threading.Thread(target=s.serve_forever, daemon=True).start()
        ports = [s.server_address[1] for s in servers]
        child = subprocess.Popen(['chromium', '--headless', '--disable-gpu', f'--user-data-dir={folder}/user', '--ignore-certificate-errors', '--no-first-run',
                                  '--disable-features=HttpsUpgrades,HttpsFirstBalancedModeAutoEnable,HttpsFirstModeV2', '--remote-debugging-port=0',
                                  f'--host-resolver-rules=MAP *:80 127.0.0.1:{ports[0]},MAP *:443 127.0.0.1:{ports[1]}', 'http://start.test/'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if not done.wait(100): print('Chromium stopped at', place[0], flat[place[0] + 1], walks[flat[place[0] + 1][0]][flat[place[0] + 1][1]], file=sys.stderr)
        child.terminate()
        child.wait()
        for s in servers: s.shutdown()
    return heard


if __name__ == '__main__':
    c = random.Random(int(sys.argv[2]))
    walks = [walk(c, i) for i in range(int(sys.argv[3]))]
    parts = [walks[i::4] for i in range(4)]
    with ThreadPoolExecutor(4) as pool: found = list(pool.map(ask_chromium, parts))
    walks, theirs = sum(parts, []), sum(found, [])
    ours = ask(sys.argv[1], walks)
    wrong = 0
    with open(sys.argv[4], 'w') if len(sys.argv) > 4 else open(os.devnull, 'w') as out:
        for w, mine, other in zip(walks, ours, theirs):
            if mine == other: out.write(json.dumps([w, other], ensure_ascii=False, separators=(',', ':')) + '\n'); continue
            # If a cookie gets another value, Chromium gives up its place among the others.
            if all(a and b and sorted(a.split('; ')) == sorted(b.split('; ')) for a, b in zip(mine, other) if a != b): continue
            wrong += 1
            if wrong < 6:
                at = next(i for i in range(len(w)) if mine[i] != other[i])
                print(*(f'{a}  {[x[:90] for x in lines]}' for a, lines in w[:at + 1]), f'ours:     {mine[at][:200]!r}', f'Chromium: {(other[at] or "nothing")[:200]!r}\n', sep='\n')
    print(len(walks), 'walks,', sum(map(len, walks)), 'pages,', wrong, 'different')
