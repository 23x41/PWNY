"""Pages with style sheets for the comparison with Chromium: random ones, and our own."""
import os, re

NAMES = open(os.path.dirname(os.path.abspath(__file__)) + '/../../os/css_names.py').read()
LONG = {line.split('|')[0].strip(): line.split('|')[2].split() for line in re.search('LONG = """(.*?)"""', NAMES, re.S)[1].strip().split('\n')}
SHORT = re.findall('"([a-z-]+)": (?:sides|"|" ")', NAMES[NAMES.index('SHORT = {'):NAMES.index('# Other names for the same')])
ALIASES = """word-wrap grid-gap inline-size block-size min-inline-size max-block-size margin-inline-start margin-inline-end margin-block-start padding-inline-end padding-block-end
border-inline-start border-block-end border-inline-end-width border-block-start-color inset-inline-start inset-block-end -webkit-box-sizing -webkit-margin-start -webkit-flex border-start-end-radius""".split()
LISTS = {name: re.search(f'^{name} = (.*)$', NAMES, re.M)[1] for name in ('SIZE', 'PLACES', 'SPREAD', 'LINES')}
SIZES = """0 0 1px 2px 10px 1.5em 2em 0.1em .5rem 12pt 1in 2.54cm 10mm 40q 3pc 10% 50% 100% -5px -1em 5vw 10vh 3vmin 2vmax 2svh 1dvw 1e1px 5 -3 1px1 1e3 0.4px 1.7px 33.3333px
calc(1px+2px) calc(1px + 2em) calc(100% - 20px) calc(100%/3) calc((1em + 2px) * 2) calc(2 * 3) calc(10px * 2 - 5%) calc(1px / 0.5) calc(-5px) calc(-1 * (10% + 3px)) min(100%, 600px)
max(10px, 2em) clamp(10px, 5vw, 2em) clamp(1rem, 2.5vw, 50%) min(10px, calc(5% + 2px), 3em) calc(1px + min(2em, 5%)) max(1px, 2) calc(1) calc(0) calc(5) calc(1px - -2px)
calc(2px*3) max(0px, -1px) calc(50% - max(1em, 20px) / 2) thin medium thick normal auto none +5px 1.px .5px 1.5.5px""".replace('\n', ' ')
SIZES = re.findall(r'[\w-]+\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)|\S+', SIZES)
COLOR_VALUES = """red Blue transparent currentcolor CURRENTCOLOR rebeccapurple #fc0 #fc08 #ff8800 #ff880080 #ff88 #ff #ggg rgb(1,2,3) rgb(10%,20%,30%) rgb(1,2%,3) rgb(1 2 3) rgb(1 2% 3)
rgb(1 2 3/50%) rgba(1,2,3,.5) rgba(1,2,3,50%) rgb(300,-5,7.6) rgb(1,2) rgb(1,2,3,4,5) rgb(none 2 3) rgb(calc(1+2),2,3) rgb(calc(1 + 2),2,3) hsl(120,100%,50%) hsl(120deg 50% 50%) hsl(0.5turn 50 50/.3)
hsla(-30,20%,70%,.9) hsl(3rad,10%,90%) hsl(120,1,2) hwb(200 20% 30%) hwb(200 80% 70%) oklch(0.7 0.1 200) oklch(62.3% 0.214 259.815) oklch(50% .05 30deg/80%) oklab(0.6 0.1 -0.05) lab(50 20 -30)
lch(60 30 120) lab(50% 20% -30%) lch(29.2345% 44.2 27) canvas canvastext linktext buttonface light-dark(red, blue) ff0000 fc0 123 1 000 123456 1234567 12ab lightgoldenrodyellow nocolor inherit""".replace('\n', ' ')
COLOR_VALUES = re.findall(r'[\w-]+\((?:[^()]|\([^()]*\))*\)|\S+', COLOR_VALUES)
OWN = {
    'font-family': ['monospace', 'sans-serif', 'serif', '"Courier New", serif', 'Foo Bar, monospace', 'Arial', 'Foo, "Menlo"', 'monospace, monospace', '12px', 'Foo,', 'a b, c', 'inherit, serif', 'Consolas'],
    'font-weight': ['bold', 'bolder', 'lighter', '100', '350', '900', '1000', '1001', '0', '450.5', 'calc(100 + 200)', 'bold bold'],
    'font-style': ['italic', 'oblique', 'oblique 10deg', 'normal', 'oblique 10', 'italic 10deg'],
    'list-style-type': ['disc', 'none', '"- "', 'lower-roman', 'upper-alpha', 'decimal', 'square'],
    'display': ['block', 'inline', 'none', 'flex', 'inline-flex', 'inline-block', 'table', 'table-cell', 'table-row', 'contents', 'list-item', 'block flow', 'inline flow-root', 'block flex', 'flow-root', 'flex inline',
                'inline table', '-webkit-box', '-webkit-inline-flex', 'inline-table', 'flex flex', 'block block', 'flow', 'bogus'],
    'background-image': ['none', 'url(a.png)', 'url("b c.png")', "url( 'd.png' )", 'url(e f)', 'none, url(x)', 'bogus'],
    'background-repeat': ['repeat', 'no-repeat', 'repeat-x', 'repeat no-repeat', 'no-repeat repeat', 'repeat-x repeat', 'space'],
    'background-position-x': ['left', 'right', 'center', '10px', '30%', 'top', 'calc(100% - 5px)'], 'background-position-y': ['top', 'bottom', 'center', '2em', 'left'],
    'text-decoration-line': ['none', 'underline', 'overline underline', 'line-through', 'underline underline', 'line-through underline overline', 'none underline'],
    'content': ['none', 'normal', '"a"', '"a\\"b"', "'x' 'y'", 'open-quote', '"\\41 b"', '"a" / "alt"', 'bogus', '""'],
}
SHORTS = {
    'border': ['1px solid red', 'solid', 'thick', 'red', 'solid 2em', 'none', '0', '1px 2px', 'solid solid', 'dashed currentcolor 0.3px', '1px solid red blue'],
    'background': ['red', 'url(a.png)', 'url(a.png) no-repeat', 'red url(x) 10px 20px / cover no-repeat', 'center / 50% auto url(y)', 'top right', 'right 10px bottom 20%', 'left top 5px', 'url(a), url(b) blue',
                   'blue, red', 'fixed border-box padding-box red', 'none', '0 0', 'left left', 'top 10px', '10px top', 'center center', 'right 3px center', 'red red', 'url(a) / cover', '50% bottom', 'content-box'],
    'font': ['12px serif', 'bold 1.5em/2 Arial, sans-serif', 'italic bold 16px monospace', 'normal small-caps 700 120%/normal serif', '12px', 'serif 12px', 'caption', 'larger monospace', 'italic italic 12px serif',
             'condensed oblique 2em/3em a b', 'menu', '1em/150% x', 'normal normal normal normal 1em x', 'normal normal normal normal normal 1em x'],
    'list-style': ['none', 'square inside', 'inside', 'none none', 'disc none', 'url(a) none', 'url(a) none none', 'lower-roman outside url(b)', '"x" inside', 'none none disc'],
    'text-decoration': ['none', 'underline', 'underline dotted red', 'red wavy line-through overline', 'solid', 'underline 2px', 'underline auto', 'blue', 'underline none', 'underline red overline'],
    'flex': ['1', 'none', 'auto', '1 1 0', '0 0 200px', '2 10%', '10px', '10px 2', '1 2', 'auto 3 4', '1 2 3', '1 auto 2', 'content', '0', '-1', 'initial', '1 1 calc(50% - 1em)'],
    'flex-flow': ['row', 'wrap', 'column wrap', 'wrap-reverse row-reverse', 'row column'],
    'border-radius': ['5px', '1px 2px', '1px 2px 3px', '1px 2px 3px 4px', '10px / 5px', '50%', '1em / 2em 3em', '1px /', '-1px'],
    'overflow': ['hidden', 'auto', 'visible scroll', 'clip', 'clip visible', 'hidden clip', 'scroll hidden', 'auto auto auto'], 'place-content': ['center', 'start end', 'baseline', 'space-between', 'center baseline'],
    'background-size': ['auto', 'cover', 'contain', '50%', '10px 2em', 'auto 20%', '30% auto', 'cover 10px', '10px cover', '-1px', '1px 2px 3px', '10px, cover', 'contain,', '5', 'bogus', '0'],
    'background-position': ['10px', 'left', 'top', 'right 10px bottom 5px', '10px 20%', 'bottom right', 'center', 'left 10px top', 'top 5px right 3em', 'center 10px', '10px center', 'left 1px 2px', 'top left 5px', '1px left'],
}
TAGS = """a abbr b big blockquote br center code dd div dl dt em h1 h2 h3 hr i li ol p pre q s small span strong sub sup table tbody td th thead tr tt u ul input button fieldset font
img section article nav label foo kbd""".split()
NUMBERS = ['0', '1', '2.5', '150%', '-1', '100', 'calc(1 + .5)', '2147483647', '99999999999', '-7', '1.0', '+3', 'auto', '0.25', '1e-1', '50%']
HTML = ['width=50', 'width=30%', 'height=20', 'align=left', 'align=center', 'align=RIGHT', 'align=middle', 'valign=top', 'valign=bottom', 'bgcolor=red', 'bgcolor=#abc', 'bgcolor=chucknorris', 'border', 'border=0',
        'border=3', 'cellpadding=5', 'cellspacing=0', 'color=blue', 'color=#12345', 'size=5', 'size=+2', 'size=-1', 'size=1', 'face=monospace', 'nowrap', 'type=a', 'type=I', 'type=square', 'noshade', 'hspace=3',
        'vspace=4', 'hidden', 'bordercolor=green', 'background=x.png', 'clear=all', 'width=10.5', 'width=0', 'size=10', 'text=red', 'link=green', 'width="5 px"', 'wrap', 'border=x', 'height=5%']


def value(c, name):
    if c.randrange(25) == 0: return c.choice(['inherit', 'initial', 'unset', 'revert', 'revert-layer', 'inherit 1px', 'INHERIT'])
    if c.randrange(14) == 0: return c.choice(['var(--a)', 'var(--b)', 'var(--c, 3px)', 'var(--d,red)', 'var(--a) var(--b)', 'var( --a )', 'calc(var(--n) * 2px)', 'var(--x,)', 'var(a)', 'env(safe-area-inset-top)',
                                              'env(foo, 5px)', 'var(--none, var(--b, bold))', '1px var(--e)'])
    if name == 'text-align' and c.randrange(3): return c.choice(['left', 'right', 'center', 'start', 'end', '-webkit-center'])
    if name in OWN: return c.choice(OWN[name])
    if name in LONG:
        kinds = ' '.join(LONG[name])
        for short, full in LISTS.items(): kinds = re.sub(rf'\b{short}\b', full.split('#')[0].replace('"', '').replace('SIZE.replace(', '').replace('PLACES +', LISTS['PLACES'].replace('"', '')), kinds)
        ways = []
        if 'length' in kinds or 'SIZE' in kinds or 'MOST' in kinds: ways += SIZES
        if 'color' in kinds: ways += COLOR_VALUES
        if 'number' in kinds or 'whole' in kinds: ways += NUMBERS * 2
        words = [word for word in kinds.split() if word not in 'inherits length percent number whole color + bare hashless own SIZE MOST match-parent'.split()]
        return c.choice(ways) if ways and (not words or c.randrange(3)) else c.choice(words + ['bogus'])
    if name in SHORTS: return c.choice(SHORTS[name])
    if name.startswith('border-') and name.endswith(('top', 'left', 'right', 'bottom', 'inline', 'block', 'start', 'end')): return c.choice(SHORTS['border'])
    kind = COLOR_VALUES if 'color' in name else LISTS['LINES'].strip('"').split() if 'style' in name else SIZES
    return ' '.join(c.choice(kind) for _ in range(c.choice([1, 1, 2, 2, 3, 4, 5])))


PROPERTIES = [name for name in LONG if name != 'direction' and not name.startswith('-pwny-')] * 2 + list(SHORTS) * 4 + SHORT + ALIASES


def declaration(c):
    way = c.randrange(12)
    if way == 0:
        return c.choice(['--a', '--b', '--c', '--d', '--e', '--n', '--A']) + ':' + c.choice(['red', '5px', 'var(--b)', 'var(--a)', 'var(--c, 2em)', '', ' ', 'bold', '3', '10px solid blue', 'initial', 'inherit',
            '{a:b}', 'var(--d) var(--e)', '1 1 50%', 'a;', ')', '"x', 'calc(1px + var(--n) * 1px)', 'var(--zz)', '/**/', '2 !important', 'unset'])
    name = c.choice(PROPERTIES)
    text = name + c.choice([':', ': ', ' : ']) + value(c, name)
    if c.randrange(10) == 0: text += c.choice([' !important', '!IMPORTANT', ' ! important', ' !important x', ' !imp'])
    if c.randrange(60) == 0: text = c.choice(['all: unset', 'all:initial', 'all: revert', 'all: red', 'color red', 'foo: bar', ': red', '{}', '@x y', 'color: red}', '(', 'width: 5px)', 'color: (red', '/* x */', '\\63olor: red',
                                             'c\\6flor: blue', 'color: r\\65 d', 'COLOR: RED', 'color/**/:/**/blue/**/', 'background: {red}'])
    return text


def simple(c, depth):
    way = c.randrange(13)
    if way < 4: return c.choice(['.x', '.y', '.z', '.X', '.x.y', '.\\78 '])
    if way == 4: return c.choice(['#i', '#j', '#I', '#1', '#\\69 '])
    if way == 5: return c.choice(['[title]', '[title=a]', '[title="A" i]', '[title~=b]', '[title^=a]', '[title$=b]', '[title*=" "]', '[title|=a]', '[ALIGN=CENTER]', '[type=A i]', '[type=A]', '[title^=""]', '[class~=x]',
                                          '[title=a', '[]', '[title!=a]', '[*|title]', '[title="a b"]', '[width="50"]'])
    if way in (6, 7): return c.choice([':first-child', ':last-child', ':only-child', ':nth-child(2)', ':nth-child(2n+1)', ':nth-child(odd)', ':nth-child(even)', ':nth-child(-n+2)', ':nth-child(n + 2)', ':nth-last-child(2)',
                                          ':first-of-type', ':last-of-type', ':only-of-type', ':nth-of-type(2n)', ':nth-last-of-type(1)', ':nth-child(2 of .x)', ':nth-last-child(odd of p, .y)', ':nth-child(+3n - 2)',
                                          ':nth-child(3 n)', ':nth-child(n- 1)', ':nth-child(0n+1)', ':nth-child(-2n+5)', ':NTH-CHILD( 2N + 1 )', ':nth-child(+ 2)', ':nth-child(n+ 2)', ':nth-child(2n1)'])
    if way == 8: return c.choice([':root', ':empty', ':link', ':any-link', ':hover', ':focus', ':checked', ':disabled', ':enabled', ':required', ':optional', ':read-only', ':read-write', ':placeholder-shown', ':lang(en)',
                                  ':lang(de)', ':dir(rtl)', ':visited', ':bogus', ':-webkit-any-link', ':defined', ':scope', ':target', '::bogus', '::-webkit-foo', ':active', ':not(:hover)'])
    if way == 9 and depth: return c.choice([':is', ':where', ':not', ':is', ':-webkit-any']) + '(' + ', '.join(selector(c, depth - 1) for _ in range(c.choice([1, 2, 2]))) + c.choice([')', ')', ')', ', )', ', :bogus)'])
    if way == 10 and depth: return ':has(' + c.choice(['', '> ', '+ ', '~ ', '']) + selector(c, depth - 1) + ')'
    if way == 11 and depth == 2: return c.choice(['::before', ':after', '::after', '::before:hover', '::first-line', '::marker', '::selection'])
    return ''


def selector(c, depth=2):
    parts = []
    for _ in range(c.choice([1, 1, 1, 2, 2, 3])):
        part = c.choice([c.choice(TAGS), c.choice(TAGS), '', '', '*', 'DIV', 'p', 'div', '*|p'] if c.randrange(40) else ['|p', 'svg|a', '5', '$', '--x', '&', 'a&', '> p']) + simple(c, depth)
        if c.randrange(3) == 0: part += simple(c, depth)
        parts.append(part or c.choice(TAGS + ['.x', '.y', '*']))
    text = parts[0]
    for part in parts[1:]: text += c.choice([' ', ' ', ' > ', '>', ' + ', ' ~ ', '~', '\n', ' /**/ ', ' || ' if c.randrange(20) == 0 else ' ']) + part
    return text


def rule(c, depth=2, nested=False):
    way = c.randrange(14)
    if way == 0 and depth:
        inside = ''.join(rule(c, depth - 1, nested) for _ in range(c.choice([1, 2])))
        if nested: inside += declaration(c)
        name = c.choice(['@media ' + c.choice(['screen', 'print', 'all', 'not print', 'only screen', 'screen and (min-width:600px)', '(max-width: 40em)', '(width >= 600px)', '(400px <= width < 801px)', '(orientation: landscape)',
            '(hover)', '(min-width:1px) and (max-width:900px)', '(min-width: 9000px) or (height > 100px)', 'not (min-width: 9000px)', '(bogus: 1)', 'not (bogus: 1)', 'print, screen', 'bogus', 'screen and', '(color)',
            '(prefers-color-scheme: dark)', '(prefers-color-scheme: light)', '', 'screen, (bogus', '(min-aspect-ratio: 1/1)', '(aspect-ratio > 2)', '(min-resolution: 1dppx)', '(-webkit-min-device-pixel-ratio: 1.5)',
            '(min-width: calc(10px + 20em))', 'not screen and (min-width: 9000px)', 'not all', '(width)', '(600px)', '(800px = width)', 'screen and (not (width < 5px))', '((width > 5px) and (height > 5px))', 'and', 'screen or (color)',
            '(900px > width > 5px)', '(5px < width > 3px)', '(max-width 500px)', '(grid: 0)', '(monochrome)']),
            '@supports ' + c.choice(['(display: flex)', '(display: bogus)', 'not (display: bogus)', '(color: red) and (width: 1px)', '(color: bogus) or (width: 1px)', 'selector(:has(a))', 'selector(:bogus)', '(--a: b)', '((color: red))',
            'not ((color: bogus) or (color: red))', '(color: red) and (width: 1px) or (width: 2px)', 'bogus(a)', 'not bogus(a)', '(width: var(--a))', '(color: red !important)', '(display)', 'not(color: red)', '(color:)']),
            '@layer ' + c.choice(['a', 'b', 'a.b', 'c', '', 'b.a', 'a, b' if c.randrange(5) == 0 else 'a']), '@bogus x', '@font-face', '@keyframes k', '@supports', '@media'])
        return name + ' {' + inside + c.choice(['}', '}', '}', '}\n'])
    if way == 1: return c.choice(['@layer c, b, a;', '@layer a.b;', '@charset "utf-8";', '@bogus;', '@layer b;', '<!--', '-->', ';', '}' if c.randrange(4) == 0 else ';', '/* { */', '@media screen;', 'a;b{}', '{}'])
    text = (c.choice(['&:first-child', '& b', '.x &', '> a', '&.x', '& + &', 'b', '.y', ':is(&, p)', '&', '+ p', '& > &', 'p', '&::before', 'div &', '.x, > .y']) if nested and c.randrange(4) else ', '.join(selector(c) for _ in range(c.choice([1, 1, 1, 2])))) + c.choice([' {', '{'])
    for _ in range(c.choice([0, 1, 2, 3, 5])):
        if depth and c.randrange(12) == 0: text += rule(c, depth - 1, True)
        else: text += declaration(c) + c.choice([';', ';', '; ', ';\n', ' ;;'])
    return text + (declaration(c) if c.randrange(2) else '') + '}'


def attributes(c):
    text = ''
    if c.randrange(2) == 0: text += ' class="' + c.choice(['x', 'y', 'x y', 'z', 'X', ' y  z ', 'x\ty']) + '"'
    if c.randrange(8) == 0: text += ' id=' + c.choice(['i', 'j', 'I'])
    if c.randrange(8) == 0: text += ' title="' + c.choice(['a', 'a b', 'A', 'a-b', '', 'b']) + '"'
    if c.randrange(3) == 0: text += ' ' + c.choice(HTML)
    if c.randrange(12) == 0: text += ' ' + c.choice(['href=x', 'lang=en', 'lang=de-AT', 'checked', 'disabled', 'required', 'readonly', 'placeholder=a', 'selected', 'type=text', 'type=submit'])
    if c.randrange(8) == 0: text += " style='" + ';'.join(declaration(c) for _ in range(c.choice([1, 2, 3]))).replace("'", '') + "'"
    return text


def random_page(c):
    page = c.choice(['', '<!doctype html>', '<!doctype html>'])
    sheets = [''.join(rule(c) + c.choice(['', '\n', ' ']) for _ in range(c.choice([1, 3, 6, 10]))) for _ in range(2)]
    way = c.randrange(8)
    begin = c.choice(['@import "SHEET";', '@import url(SHEET) screen;', '@import url("SHEET") layer(a);', '@import "SHEET" print;', '@import "SHEET" layer supports(color: red);', '@import "SHEET" supports(color: bogus);']) if way == 0 else ''
    page += f'<style{c.choice(["", "", "", " media=screen", " media=print", " type=text/css", " type=x"]) if c.randrange(5) == 0 else ""}>{begin}{sheets[0].replace("</", "")}</style>'
    if way == 1: page += c.choice(['<link rel=stylesheet href="SHEET">', '<link rel="alternate stylesheet" title=a href="SHEET">', '<link rel=STYLESHEET media=print href="SHEET">', '<link rel=stylesheet href="SHEET" media="screen">'])
    if way == 2: page += f'<style>{sheets[1].replace("</", "")}</style>'
    if c.randrange(6) == 0: page += f'<body{attributes(c)}>'
    for _ in range(c.choice([3, 6, 12])):
        tag = c.choice(TAGS)
        page += f'<{tag}{attributes(c)}>'.replace(' title=' if tag == 'img' else ' ?', ' data=') + c.choice(['', '', 'x', ' ', '<!-- -->'])
        if c.randrange(2): page += f'</{c.choice([tag, tag, c.choice(TAGS)])}>'
    return page, sheets[1] if way < 2 else '', c.choice([800, 400, 1000]), 600


T='''a abbr acronym address applet area article aside audio b base basefont bdi bdo bgsound big blink blockquote br button canvas center cite code col colgroup data datalist dd del details dfn dialog dir div dl dt em embed fieldset figcaption figure font footer form h1 h2 h3 h4 h5 h6 header hgroup hr i iframe img input ins kbd label legend li link listing main map mark marquee menu meta meter nav nobr noembed noframes noscript object ol optgroup option output p param picture pre progress q rb rp rt rtc s samp search section select slot small source span strike strong style sub summary sup svg table tbody td template textarea tfoot th thead time title tr track tt u ul var video wbr xmp foo'''.split()
PAGES=[]
for d in ('<!doctype html>',''):
    for t in T: PAGES.append(f'{d}<{t}>x</{t}>')
    PAGES+= [d+'<table><caption>a</caption><colgroup><col></colgroup><thead><tr><th>a<tbody><tr><td>b<tfoot><tr><td>c</table>', d+'<ul><li>a<ul><li>b<ul><li><ol><li></ul><dl><dt><dd><ul></ul><dl></dl></dl><menu><li></menu><dir><li></dir>',d+'<table><tr><td><table><tr><td></table></table>',d+'<dl><ul></ul></dl>',d+'<div hidden>',d+'<details open><summary>a</summary>b',d+'<dialog open>a']
    for t in 'text search tel url email password number file submit image reset button hidden'.split(): PAGES.append(f'{d}<input type={t}>')
for t in ('button','input','textarea','input type=submit'): PAGES.append(f'<!doctype html><{t} disabled>')
PAGES += ['<style>body{color:red}</style><div style="color:blue"><table><tr><td>a</table>', '<body text=green><font color=blue><table><td>', '<style>table{color:blue}</style><body text=red><table><td>',
          '<!doctype html><style>*{display:inline}</style><input><select></select><textarea></textarea><button>x</button><img><meter></meter><progress></progress><input type=checkbox>',
          '<!doctype html><svg width=20 height=30></svg><svg width=50%></svg>', '<!doctype html><style>table{border:1px solid red}</style><table><thead><tr><th>a<tbody><tr><td>b</table>',
          '<!doctype html><input type=checkbox><input type=radio>', '<!doctype html><style>\ufeffp{color:red} p{margin:0}</style><p>']

SIZES = ''.join(f"<code style='font-size:{size}'>x</code>" for size in 'xx-small x-small small medium large x-large xx-large xxx-large'.split()) + ''.join(f'<tt><font size={i}>x</font></tt>' for i in range(1, 8))
PAGES += ['<hr size=-1><hr size=0><hr size=x><hr size=""><hr size=7>', '<table valign=top><tr><td>', '<!doctype html><div style="color:red}"><div style="order:1;};order:3"><div style="order:1;a{b:c}order:3">', SIZES, '<!doctype html>' + SIZES,
          "<!doctype html><kbd style='font:caption'>x<tt>y", '<!doctype html><style>::before:hover, b{order:7} ::before::marker, i{order:3}</style><b><i>']

for show in 'table inline-table table-row table-cell inline block'.split():
    PAGES += [f"<!doctype html><div style='display:{show};overflow:{way}'>" for way in ('scroll', 'hidden auto', 'hidden', 'clip', 'hidden visible')]
PAGES += [f"<!doctype html><input style='padding-right:{way}'>" for way in ('var(a)', 'var(--a', 'var(--a b)', 'var(--a,)', 'var(--)', 'var()', 'var(--a) var(b)', 'calc(var(--a b))', 'foo(var(a))', 'var(1)', 'var( --a )',
          'var(--a,!)', 'var(--a;)', 'var(--a,var(b))', 'env()', 'env(--a)', 'env(a b)', 'env(1)', 'env(a 1)', 'env(a,2px)')]
PAGES += [f"<!doctype html><{one} style='overflow:scroll'>" for one in ('textarea', 'input type=submit', 'input type=file', 'input type=image', 'input type=hidden', 'input type=range', 'button', 'select', 'input type=radio', 'input', 'img', 'iframe')]
PAGES += [f'<{one}>' for one in ('img align=center', 'img align=middle', 'img align=abscenter', 'img align=left', 'img align=right', 'object align=center', 'input type=image align=left')]
PAGES += [f'<!doctype html><input type={one}>' for one in 'text color range number date time month week datetime-local password email tel url search reset button'.split()]
PAGES += ['<!doctype html><table><tr align=left><th>a<th align=right>b</table><table style="text-align:right"><tr><th>c</table><div style="text-align:right"><table><tr><th>d</table></div>',
          '<center><div style="display:table">a</div><table style="display:block"><td>b</table></center>', '<!doctype html><style>html{display:contents}</style>a']
PAGES += [f'<!doctype html><style>*{{display:{one}}}</style><input><button>a</button><select></select><textarea></textarea>' for one in ('table', 'inline-table', 'table-cell', 'flex', 'block')]
for name in ('inset-inline-start inset margin-inline-start margin-block-end padding-block-start block-size inline-size min-block-size max-inline-size border-inline-width border-block-start-width -webkit-margin-start '
             '-webkit-padding-end gap flex-basis text-indent left width margin border-width padding-top').split(): PAGES.append(f"<div style='border:solid;display:flex;{name}:7'>")
PAGES += [f"<div style='border:solid;{name}:{color}'>" for name in ('border-block-start-color', 'border-top-color', 'border-color', 'border-top') for color in ('ff0000', 'solid ff0000')]
PAGES += ['<!doctype html><svg width=1em height="2.5em"></svg><svg width=7></svg><svg width=-3></svg><svg width="calc(1px + 2em)"></svg>',
          '<!doctype html><style>p{text-wrap:nowrap}b{text-wrap:balance;order:1}i{white-space:pre;text-wrap:foo}</style><p>a</p><b>b</b><i>c</i>']
PAGES += ['<!doctype html><div style="text-align:right"><p style="text-align:match-parent">a</p></div><div style="text-align:center"><p style="text-align:match-parent">c',
          ''.join(f'<p style="font-weight:{weight}"><b>a</b><i style="font-weight:lighter">b</i><i style="font-weight:bolder">c</i></p>' for weight in (1, 100, 300, 349, 350, 400, 549, 550, 600, 700, 749, 750, 900, 950)),
          '<!doctype html><style>div /* a */ /* b */ b{order:1} div/**/b{order:2} div /**/>/**/ i{order:3} .x/**/.y{order:4} .x /**/ .y{order:5}</style><div><b>a</b><i>b</i><p class=x><u class="x y">c']
PAGES.append('<!doctype html><style>@property --a{syntax:"*";inherits:false;initial-value:solid}@property --b{syntax:"*";inherits:true;initial-value:7}@property --c{syntax:"*";inherits:false}'
             '@property --d{syntax:"*";initial-value:3}@property --e{inherits:true;initial-value:3}@property --f{syntax:"<number>";inherits:true}@property g{syntax:"*";inherits:true;initial-value:3}'
             'p,b,i{border-style:var(--a);order:var(--b);z-index:var(--c,5)}b{--c:4}#x{--a:dotted;--b:8;--c:9}#y{--a:inherit;--c:inherit}#z{--a:initial;--b:initial}u{order:var(--d);z-index:var(--e);flex-grow:var(--f)}'
             'p::before{content:"a";border-style:var(--a)}</style><p id=x>a<b>b</b><i id=y>c<i>d</i></i><i id=z>e</i></p><p>f<u>g</u>')
PAGES += ['<!doctype html><div popover>a</div><div popover=manual>b</div><dialog popover>c</dialog><dialog open>d</dialog><dialog>e</dialog>',
          '<!doctype html>' + ''.join(f'<input type={one} disabled>' for one in 'checkbox radio range color file image hidden date submit text'.split()) + '<select disabled></select><textarea disabled></textarea>']
PAGES += ['<!doctype html><style>*{all:unset}</style><input><button>a</button><select></select><textarea></textarea><meter></meter><progress></progress><input type=checkbox>',
          '<!doctype html><input type=checkbox style="border:solid red 5px;padding:3px"><input type=radio style="border:solid red 5px;padding:3px;-webkit-appearance:none"><textarea style="overflow:hidden visible"></textarea>']
PAGES += [f'<!doctype html><p style="{one}"><b style="background-size:inherit;object-fit:inherit">a</b>' for one in [f'background-size:{way}' for way in SHORTS['background-size']] +
          [f'background:{way}' for way in ('url(a) 0 0/10px', 'url(a) center/cover no-repeat', 'url(a) 1px 2px/50% auto, red', 'url(a)/10px', '0 0/5px 6px 7px', 'url(a) 0 0/contain 1px', 'url(a) 0/-1px', 'inherit')] +
          [f'object-fit:{way}' for way in ('cover', 'contain', 'none', 'scale-down', 'fill', 'auto', 'cover cover')] + ['-webkit-background-size:7px 8px', 'background-size:3px;background:red']]
