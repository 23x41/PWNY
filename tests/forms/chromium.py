"""Compares os/forms.pwny with Chromium. Needs `chromium`, so it isn't a part of `cargo test`.
Usage: chromium.py PROGRAM SEED FORMS [FILE]   Into the file go the forms, with what Chromium sent, for forms.py. That's how random.txt was made.
PROGRAM is made from form.pwny. A script does to each page what the orders say, and the server writes down what comes."""
import html, http.server, json, os, random, re, subprocess, sys, tempfile, threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from forms import compare, show

SCRIPT = '''<script>onload = () => {
  const node = id => document.getElementById(id)
  let sent = false
  addEventListener('submit', () => sent = true)
  for (const order of %s) {
    if (sent) break
    const [what, id, ...rest] = order.split(' '), n = node(id), text = rest.join(' ')
    if (!n) continue
    if (what == 'c') n.click()
    const free = !n.matches(':disabled') && !n.readOnly
    if (what == 't' && free) n.value += text
    if (what == 'b' && free && text != 0) n.value = [...n.value].slice(0, text ? -text : undefined).join('')
    if (what == 'o' && free && n.options[text] && !n.options[text].matches(':disabled')) { const o = n.options[text]; n.multiple ? o.selected = !o.selected : n.selectedIndex = text }
  }
  setTimeout(() => location.replace('/none'), 250)
}</script>'''
WORDS = ['1', 'a b', '&<">', 'caf\u00e9', '', 'x=y&z', '\u2654 \U0001f40e', "it's", '100%', ' s ', 'a+b', '~*-._!()', '2\n3', '\n\nq\r\n', '[]', '\u00a0']


def attribute(name, text): return f' {name}="{html.escape(text)}"' if text is not None else ''


def control(c, ids):
    """One control, and the orders for it"""
    i = f'i{len(ids)}'
    ids.append(i)
    name = attribute('name', c.choice(['a', 'b', 'c', 'n m', 'x"y', '\u00e4', '', None, 'a\nb', '_charset_', 'isindex']))
    value = c.choice([*WORDS, None])
    more = ''.join(w for w in [' disabled', ' readonly'] if c.random() < .06) + (f' form={c.choice(["f", "g", "nobody"])}' if c.random() < .12 else '')
    kind = c.choice('text text text area area box box radio radio radio list list many submit submit reset hidden image button range color file number search email odd'.split())
    if c.random() < .08 and kind in ('text', 'area', 'box', 'radio'): more += ' required'
    typed = c.choice(['', 'new', 'x y', '\u00e9\u00e8', '7'])
    write = [f't {i} {typed}'] * (c.random() < .5) + [f'b {i} {c.randint(0, 5)}'] * (c.random() < .2)
    if kind == 'area': return f'<textarea id={i}{name}{more}>{html.escape(value or "")}</textarea>', write
    if kind in ('box', 'radio'):
        return f'<input id={i} type={dict(box="checkbox", radio="radio")[kind]}{name}{attribute("value", value)}{more}{" checked" * (c.random() < .4)}>', [f'c {i}'] * (c.random() < .5)
    if kind in ('list', 'many'):
        options = ''
        for _ in range(c.randint(0, 5)):
            one = f'<option{attribute("value", c.choice([None, None, *WORDS]))}{" selected" * (c.random() < .2)}{" disabled" * (c.random() < .15)}>{html.escape(c.choice(WORDS))}' + c.choice(['', '</option>', ' <!-- x --> y', '\n'])
            options += one if c.random() < .85 else f'<optgroup label=x{" disabled" * (c.random() < .4)}>{one}</optgroup>'
        size = c.choice(['', '', '', ' size=3', ' size=1', ' size=0', ' size=x']) + ' multiple' * (kind == 'many')
        return f'<select id={i}{name}{size}{more}>{options}</select>', [f'o {i} {c.randint(0, 4)}'] * c.choice([0, 1, 2])
    if kind == 'button': return f'<button id={i}{name}{attribute("value", value)}{more}{c.choice([""] * 3 + [" type=button", " type=reset", " type=odd"])}>words</button>', [f'c {i}'] * (c.random() < .3)
    if kind == 'range': return f'<input type=range id={i}{name}{attribute("value", c.choice([None, "3", "7.3", "-5", "500", "x"]))}{c.choice(["", " min=2 max=9", " min=-10 max=-2 step=3", " max=5 step=.3", " step=any", " min=5 max=1", " max=50 step=7"])}{more}>', []
    if kind == 'color': return f'<input type=color id={i}{name}{attribute("value", c.choice([None, "#AbCdEf", "#123456", "#12345g"]))}{more}>', []
    if kind == 'number': return f'<input type=number step=any id={i}{name}{attribute("value", c.choice([None, "3", "-7.25", "x", "1e3", ".5", "5.", "--1"]))}{more}>', []
    if kind in ('submit', 'reset', 'image', 'file', 'hidden'): write = [f'c {i}'] * (c.random() < .2 and kind in ('submit', 'reset'))
    if kind == 'submit' and c.random() < .4: more += c.choice([' formaction=/other', ' formmethod=post', ' formmethod=get', ' formenctype=text/plain', ' formenctype=multipart/form-data', ' formnovalidate'])
    if kind == 'file': value = None
    if kind == 'text': kind = c.choice(['text', 'TEXT', 'password', 'tel'])
    return f'<input type={kind} id={i}{name}{attribute("value", value)}{more}>', write


def form(c):
    ids, orders, parts = [], [], []
    for _ in range(c.randint(2, 9)):
        text, todo = control(c, ids)
        orders += todo
        if c.random() < .12: text = f'<fieldset{" disabled" * (c.random() < .5)}>{c.choice(["", "<legend>" + control(c, ids)[0] + "</legend>"])}{text}</fieldset>'
        if c.random() < .12: text = f'<label id=l{len(ids)}{c.choice(["", f" for={c.choice(ids)}"])}>label {text}</label>'; orders += [f'c l{len(ids)}'] * (c.random() < .5)
        if c.random() < .05: text = f'<{c.choice(["template", "table", "table><tr><td", "p", "b"])}>{text}'
        if c.random() < .04: text += c.choice(['</form>', '<form id=g action=/g>', '</div>'])
        parts.append(text)
    head = ' id=f' + c.choice([' action=/go', ' action="/go?old=1#x"', ' action=""', '', ' action="  rel/go  "', ' action="?q"']) + c.choice(['', '', ' method=post', ' method=POST', ' method=odd', ' method=get'])
    head += c.choice(['', '', ' enctype=multipart/form-data', ' enctype=text/plain', ' enctype=odd']) + ' novalidate' * (c.random() < .6)
    page = f'{c.choice(["", "<div>", "<table>"])}<form{head}>{"".join(parts)}<input type=submit id=last{c.choice(["", " name=go"])}></form>'
    # A wrong one stops Chromium, and we leave that to the server.
    if 'type=email' in page and 'novalidate>' not in page: page = page.replace(f'<form{head}', f'<form{head} novalidate', 1)
    c.shuffle(orders)
    return '<!doctype html><meta charset=utf-8>' + page, orders[:6] + ['c last'] * (c.random() < .95)


def ask_chromium(cases):
    got, done = [], threading.Event()
    class Server(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            path = self.requestline.split()[1]
            if path in ('/favicon.ico',): self.send_response(404); self.end_headers(); return
            page = self.command == 'GET' and path == f'/forms/page?old=1&n={len(got)}'
            if page:
                text = cases[len(got)][0].replace('<meta charset=utf-8>', '<meta charset=utf-8>' + SCRIPT % json.dumps(cases[len(got)][1]).replace('<', '\\u003c'), 1)
            else:
                body = self.rfile.read(int(self.headers.get('Content-Length') or 0)).decode()
                kind = self.headers.get('Content-Type') or ''
                if 'boundary=' in kind: kind, border = kind.split('boundary='); kind += 'boundary='; body = body.replace(border, 'BORDER')
                # Where a picture is that a script clicks on depends on the letters in front of it.
                path, body = (re.sub(r'((?:^|[?&."])[xy](=|"\r\n\r\n))-\d+', r'\g<1>0', text) for text in (path, body))
                got.append(['nothing', '', '', ''] if path == '/none' else [self.command, path.replace(f'&n={len(got)}', ''), kind, body])
                text = ''
            if len(got) == len(cases): done.set()
            elif not page: text = f'<script>location.replace("/forms/page?old=1&n={len(got)}")</script>'
            self.send_response(200)
            self.send_header('Content-Type', 'text/html; charset=utf-8')
            self.end_headers()
            self.wfile.write(text.encode())
        do_POST = do_GET
        def log_message(self, *_): pass
    server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Server)
    server.handle_error = lambda *_: None
    threading.Thread(target=server.serve_forever, daemon=True).start()
    got_start = f'http://127.0.0.1:{server.server_address[1]}/forms/page?old=1&n=0'
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        child = subprocess.Popen(['chromium', '--headless', '--disable-gpu', f'--user-data-dir={folder}/user', '--no-first-run', '--remote-debugging-port=0', got_start], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if not done.wait(50): print('Chromium stopped at', len(got), cases[len(got)], file=sys.stderr)
        child.terminate()
        child.wait()
    server.shutdown()
    return got


if __name__ == '__main__':
    c = random.Random(int(sys.argv[2]))
    cases = [form(c) for _ in range(int(sys.argv[3]))]
    parts = [cases[i::5] for i in range(5)]
    with ThreadPoolExecutor(5) as pool: theirs = [got for part, found in zip(parts, pool.map(ask_chromium, parts)) for got in zip(part, found)]
    all_of_them = [(p, o, t) for (p, o), t in theirs]
    wrong = compare(sys.argv[1], all_of_them)
    bad = {json.dumps(w[0]) for w in wrong}
    show(sorted(wrong, key=lambda w: len(w[0][0])), len(all_of_them), 'forms')
    if len(sys.argv) > 4:
        with open(sys.argv[4], 'w') as out:
            for p, o, t in all_of_them:
                if json.dumps((p, o)) not in bad: out.write(json.dumps([p, o, t], ensure_ascii=False, separators=(',', ':')) + '\n')
