"""Pages for the comparison with Chromium: random ones, and our own."""

D = '<!doctype html>'
WORDS = """a an the of chess pawn knight bishop rook queen king board castle opening middlegame endgame well-known e4/e5 (check) mate! really? 1-0 3.14 x=5 sacrifice, zwischenzug;
fianchetto: "quoted" it's https://example.com/a/b?c=d&amp;e=f naïve Ärger über страница αβγ — – … • 100% $5 #1 &nbsp; co&shy;op&shy;er&shy;ation <wbr>""".split()

# Our own pages. Each is about one thing.
PAGES = [D + page for page in """
<p>one<p>two
<div style="margin:20px"><div style="margin:30px">a</div></div><div style="margin:10px">b</div>
<div style="margin:20px"><div style="margin:-30px 0">a</div></div><div style="margin:-10px 0">b</div>
<div style="margin:20px 0"></div><div style="margin:30px 0"><div style="margin:40px 0"></div></div>a
<div style="border:1px solid;margin:20px"><p>a</p></div><p>b
<div style="padding:1px"><p>a<p>b</div>
<div style="overflow:hidden"><p>a</div><p>b
<div style="height:50px"><p>a</div><p>b
<div style="min-height:50px;margin-bottom:10px"><p>a</div><p>b
<div style="width:50%"><div style="width:50%;margin:0 auto">a b</div><div style="margin-left:auto;width:30px">c</div></div>
<div style="width:300px;padding:10px;border:5px solid;box-sizing:border-box">a<div style="width:100%;padding:10%">b</div></div>
<div style="max-width:200px">one two three four five six seven eight nine ten</div><div style="min-width:900px">a</div>
<div style="width:100px;text-align:center">one two three<br>four</div><div style="width:100px;text-align:right">one two three</div><div style="width:130px;text-align:justify">one two three four five six seven</div>
<center><table><tr><td>a</table><div style="width:100px">b</div>c</center>
<div style="text-indent:30px;width:150px">one two three four five six<p>seven</div>
<div style="line-height:30px">a<span style="line-height:50px">b</span>c<small>d</small></div><div style="line-height:1">a<big>b</big></div><div style="line-height:0.5">a</div>
a<sub>b</sub>c<sup>d</sup><span style="vertical-align:10px">e</span><span style="vertical-align:-50%">f</span><span style="vertical-align:middle;font-size:30px">g</span>
<span style="vertical-align:top;font-size:10px">a</span><span style="font-size:40px">b</span><span style="vertical-align:bottom">c</span><span style="vertical-align:text-top;font-size:10px">d</span><span style="vertical-align:text-bottom;font-size:10px">e</span>
a <span style="padding:5px 10px;border:3px solid;margin:0 7px">b c</span> d<br><div style="width:80px">one <span style="padding:5px;border:1px solid">two three four</span> five</div>
<div style="width:300px">a <span>b<div>c</div>d</span> e</div><div>a<span style="padding:3px"><div style="margin:10px">b</div></span></div>
<pre>a  b
	c	d

 e </pre>
<div style="white-space:pre-wrap;width:60px">one  two   three
four </div><div style="white-space:pre-line;width:60px">one  two   three
four </div><div style="white-space:nowrap;width:60px">one two three</div>
<div style="width:60px;overflow-wrap:break-word">a incomprehensibilities b</div><div style="width:60px;word-break:break-all">a incomprehensibilities b</div><div style="width:60px">a incomprehensibilities b</div>
<div style="width:60px">co&shy;op&shy;er&shy;ation and well-known e4/e5 a&nbsp;b&nbsp;c&nbsp;d</div>
<div style="letter-spacing:3px;word-spacing:10px">one two <b style="letter-spacing:-1px">three</b></div>
<div style="text-transform:uppercase">straße ä</div><div style="text-transform:capitalize">one two-three it's</div>
<div style="width:200px"><div style="float:left;width:50px;height:50px"></div>one two three four five six seven eight nine ten eleven twelve</div>
<div style="width:200px"><div style="float:right;width:50px;height:50px"></div><div style="float:left">a</div>one two three four five six seven eight nine ten eleven twelve</div>
<div style="width:200px">one two <div style="float:left;width:50px;height:50px"></div>three four five six seven eight nine</div>
<div style="width:200px">one two three four <div style="float:left;width:150px;height:50px"></div>five six seven eight nine</div>
<div style="width:200px"><div style="float:left;width:90px;height:30px"></div><div style="float:left;width:90px;height:50px"></div><div style="float:left;width:90px;height:30px"></div><div style="float:left;width:120px;height:30px"></div></div><p>a
<div style="float:left;width:50px;height:50px"></div><p style="clear:both">a<p>b
<div><div style="float:left;height:50px;width:50px"></div><div style="clear:both"></div></div><p>a
<div style="overflow:hidden;border:1px solid"><div style="float:left;height:50px;width:50px"></div></div>a
<div style="width:200px"><div style="float:left;width:50px;height:50px"></div><div style="overflow:hidden">one two three four five six seven</div><table><tr><td>one two three four</table></div>
<div style="width:200px"><div style="float:left;width:150px;height:50px"></div><div style="overflow:hidden;width:100px">one</div></div>
<div style="width:200px"><div style="float:left;width:150px;height:50px"></div>incomprehensibilities</div>
<div style="float:left">one two</div><div style="float:left;max-width:50px">one two</div><div style="float:left;width:min-content">one two</div><div style="float:right;padding:10px">a<p>b</div>
<div style="position:relative;width:200px;height:100px;border:3px solid;padding:5px"><div style="position:absolute;right:10px;bottom:5px">a</div><div style="position:absolute;left:0;right:0;top:50%">b</div><p style="position:absolute">c</p><div style="position:absolute;inset:10px;margin:auto;width:20px;height:20px"></div></div>
<p style="position:relative;left:10px;top:-5px">a<span style="position:relative;top:3px;right:2px">b</span></p>c
<div style="position:fixed;bottom:0;width:100%;height:20px">a</div><div style="width:50px;position:absolute;left:100px">one two three</div>
a<span style="position:relative">b c<i style="position:absolute;left:100%;top:100%">d</i></span>
<ul><li>one<li>two<ul><li>three</ul><li></ul><ol start=9><li>a<li>b</ol>
<ul style="list-style-position:inside"><li>one<li style="list-style-type:decimal">two<li style="list-style-type:lower-roman">three<li style="list-style-type:none">four<li style="list-style-type:upper-alpha">five</ul>
<ol reversed style="list-style-position:inside"><li>a<li>b<li value=20>c<li>d</ol>
<dl><dt>a<dd>b<dd>c</dl><blockquote>d</blockquote><hr><h1>e</h1><h2>f</h2><address>g</address>
<div>a<div style="display:inline-block;width:50px;border:1px solid">b c d e f</div>g<div style="display:inline-block;vertical-align:top;height:50px">h</div><span style="display:inline-block;overflow:hidden">i</span></div>
<div style="display:inline-block"></div><div style="display:inline-block;width:20px;height:20px;margin:5px"></div>a
<table><tr><td>a<td>b b b<tr><td>c c<td>d</table>
<table border=1 cellpadding=5 cellspacing=0><tr><th>a<th>b<tr><td>one two three<td>d</table>
<table style="width:100%"><tr><td>a<td>one two three four<td style="width:100px">b</table><table style="width:100%"><tr><td style="width:30%">a<td>one two three four<td>b</table>
<table style="width:300px"><tr><td colspan=2>one two three four five<td>a<tr><td>b<td>c<td>d</table>
<table><tr><td rowspan=2>one<br>two<br>three<br>four<td>a<tr><td>b<tr><td>c<td>d</table>
<table style="width:200px;height:200px"><tr><td>a<td style="height:50px;vertical-align:top">b<tr><td style="vertical-align:bottom">c<td>d</table>
<table style="border-collapse:collapse"><tr><td style="border:1px solid">a<td style="border:3px solid">b<tr><td style="border:5px solid">c<td>d</table>
<table style="border-collapse:collapse;border:4px solid"><tr><td>a<td>b</table>
<table><caption>one two three</caption><tr><td>a</table><table><caption style="caption-side:bottom">one</caption><tr><td>a</table>
<table style="table-layout:fixed;width:300px"><tr><td style="width:50px">incomprehensibilities<td>b<td style="width:20%">c</table>
<table><tbody><tr><td style="font-size:30px;vertical-align:baseline">a<td style="vertical-align:baseline">b</table><table><tr><td>a</table><table><tfoot><tr><td>foot<tbody><tr><td>body<thead><tr><td>head</table>
<table><col style="width:100px"><col><tr><td>a<td>b</table><table><tr><td style="width:50%">a<td>one two three</table>
<div style="display:table">a<div style="display:table-cell">b</div><div style="display:table-cell">c</div></div><div style="display:table-row">d</div>
<div style="display:table-cell;width:50px">a</div><div style="display:table-cell">b</div>c
<table style="width:50px"><tr><td>one two three four</table><div style="width:80px"><table><tr><td>one two three<td>four five six</table></div>
<div style="display:flex"><div>a</div><div>b b b</div>c</div>
<div style="display:flex;width:300px"><div style="flex:1">a</div><div style="flex:2">b</div><div style="width:50px">c</div></div>
<div style="display:flex;width:100px"><div>one two three</div><div>incomprehensibilities</div><div style="flex-shrink:0">four five</div></div>
<div style="display:flex;justify-content:space-between;align-items:center;height:100px;width:300px"><div>a</div><div style="height:50px">b</div><div style="font-size:30px">c</div></div>
<div style="display:flex;justify-content:center;gap:10px;align-items:baseline;width:300px"><div>a</div><div style="font-size:30px">b</div><div style="align-self:flex-end">c</div><div style="align-self:stretch">d</div></div>
<div style="display:flex;flex-wrap:wrap;width:200px;gap:5px 10px"><div style="width:80px">a</div><div style="width:80px">b</div><div style="width:80px">c</div><div style="flex:1 0 50px">d</div></div>
<div style="display:flex;flex-wrap:wrap;width:200px;height:200px;align-content:space-around"><div style="width:80px">a</div><div style="width:80px">b</div><div style="width:80px">c</div></div>
<div style="display:flex;flex-direction:column;width:200px"><div>a</div><div style="align-self:center">b</div><div style="margin-left:auto">c</div></div>
<div style="display:flex;flex-direction:column;height:200px;width:200px"><div style="flex:1">a<div style="height:50%">x</div></div><div>b</div><div style="margin-top:auto">c</div></div>
<div style="display:flex;flex-direction:row-reverse;width:200px"><div>a</div><div style="order:-1">b</div><div style="margin-right:auto">c</div></div>
<div style="display:flex"><div style="margin-left:auto">a</div></div><div style="display:inline-flex;border:1px solid"><div>a</div><div>b</div></div>c
<div style="display:flex;width:300px"><div style="display:flex;flex:1"><div style="display:flex;flex-direction:column;flex:1"><div style="flex:1">a</div><div>b</div></div><div style="height:60px">c</div></div></div>
<div style="display:flex;position:relative;height:50px;justify-content:center;align-items:center"><div style="position:absolute">one</div></div>
<input><input type=checkbox><input type=radio><textarea></textarea><select><option>one<option>two three</select><button>ok</button><input type=submit><input type=reset value=go>
<button style="height:50px;width:100px">a<br>b</button><input style="width:100%"><textarea rows=5 cols=10></textarea><input size=5>
<fieldset><legend>one</legend><p>two</fieldset><fieldset>three</fieldset><details><summary>one</summary>two</details><details open><summary>one</summary>two</details>
<svg width=20 height=10></svg><svg viewBox="0 0 100 50" width=40></svg><div style="width:200px"><svg viewBox="0 0 100 50"></svg></div><canvas width=30 height=20></canvas><video width=100 height=50></video><iframe></iframe>
<q>a <q>b</q></q><style>p::before{content:"x "}p::after{content:"";display:block;height:10px}.c::after{content:"";display:table;clear:both}</style><p>a<div class=c><div style="float:left;height:30px;width:10px"></div></div>b
<body style="margin:0"><div style="height:100%">a</div><div style="height:50vh">b</div>
<html style="height:100%"><body style="height:100%;margin:0"><div style="height:50%">a</div><div style="min-height:25%">b</div>
<div style="width:200px;padding:5%">a</div><div style="margin:5% 10%">b</div><div style="width:calc(100% - 50px)">c</div>
<table style="margin:auto"><tr><td>a</table><table align=right><tr><td>a</table>one two
""".replace('\n\n', '\0\0').split('\n<') if page.strip()]
PAGES = [D + '<' + page[len(D):].replace('\0\0', '\n\n').strip('\n') if not page[len(D):].lstrip().startswith('<') else page.replace('\0\0', '\n\n').strip('\n') for page in PAGES]

# What planted mistakes got past
PAGES += [
    '<!doctype html><p style="text-transform:uppercase">aàÿßæœőłžıdž αάλως яёђҁѡ ab1</p><p style="text-transform:lowercase">AÀŸÆŒŐŁŽ ΑΆΣΛΩ ЯЁЂҀѠ AB1</p><p style="text-transform:capitalize">ab àb αb яb 1b "b (b b-b</p>'
    '<p style="text-transform:uppercase;width:60px">ijij ĸĸ łł żż ůů жж щщ</p><p style="text-transform:lowercase">ĲĴĶ ĹĽŁ ŃŇ ŐŒ ŸŹŻŽ ΑΒΓΔΩ АБВЯЀЏ ѠҊԀ</p>',
    '<!doctype html><div style="padding:9px">a<div style="float:left;width:30px;height:50px"></div>b<br style="clear:left">c</div><div style="padding:9px">a<div style="float:right;width:30px;height:60px"></div><br style="clear:right">c<br style="clear:both">d</div>',
    *(f'<!doctype html><table style="border-collapse:collapse"><tr><td style="border:3px {a}">a<td style="border:3px {b}">b<tr><td style="border:5px {b}">a<td style="border:1px {a}">b</table>' for a, b in [('dotted', 'solid'), ('dashed', 'double'), ('ridge', 'hidden'), ('groove', 'none')]),
    '<!doctype html><table style="height:200px;min-height:250px"><tr><td style="margin:30px">a<td style="margin:5px;padding:2px">b<tr height=20><td>c</table><table style="min-height:90px"><tr><td>a<tr><td>b</table>',
    '<!doctype html><div style="width:200px">a <span>b<div style="position:relative;top:7px;left:3px">c</div>d <span><div style="position:relative;bottom:20%">e</div></span></span></div>',
    '<!doctype html><div style="display:flex">a <b>b</b><br>c<i>d</i><p>e</p>f</div><div style="display:inline-flex;flex-wrap:wrap;width:50px"><p>aaaa</p><p>bbbb</p><p style="height:50px">cccc</p></div> x',
    '<!doctype html><div style="position:absolute;min-height:60%;top:0;right:0;border:2px solid">a</div><div style="display:inline-block;min-height:50px;border:3px solid">b</div><div style="overflow:auto;height:60px;padding:2px">a<br>b</div>c',
    '<!doctype html><p style="display:inline-block;height:90px;margin:3px">a<br>b</p> c <button>d<br>e</button> <b style="font-size:30px;position:relative;top:3px">f</b><sup>g<sub>h</sub></sup>',
    '<!doctype html>' + ''.join(f'<ol start=27 style="list-style-position:inside;list-style-type:{kind}"><li>a<li>b</ol>' for kind in ('lower-alpha', 'lower-latin', 'upper-alpha', 'upper-latin', 'lower-roman', 'upper-roman', 'decimal', 'decimal-leading-zero', 'square')),
    '<!doctype html><table><colgroup width=90><col><col width=40></colgroup><colgroup span=2 style="width:70px"></colgroup><col><tr><td>a<td>b<td>c<td>d<td>e</table><table height=100><tr><td rowspan=2>a<td>b<tr><td>c</table>',
    '<!doctype html><p> a  </p><p>b <i> c</i> </p> <span>d </span> e <div style="width:60px">one <b>two </b>  <i> three</i> </div>',
]


def random_page(chance):
    """A page with random boxes, and the size of its window"""
    def some(*things): return chance.choice(things)
    def maybe(share): return chance.random() < share
    def size(): return some('0', '1px', '5px', '10px', '17px', '30px', '1em', '5%')
    def length(): return some('20px', '50px', '77px', '100px', '150px', '200px', '33%', '50%', '100%', '5em', '12.5px')
    def words(amount): return ' '.join(chance.choice(WORDS) for _ in range(amount))
    def style(inner, outer):
        out = []
        def add(share, *things):
            if maybe(share): out.append(chance.choice(things))
        add(.15, *(f'margin:{size()}' for _ in range(3)), f'margin:{size()} auto', f'margin-top:-{size()}', f'margin-left:{size()}', f'margin-bottom:{size()}', f'margin:{size()} {size()}')
        add(.15, f'padding:{size()}', f'padding:{size()} {size()}', f'padding-left:{size()}', f'padding-top:{size()}')
        add(.12, 'border:1px solid', 'border:3px solid', 'border-left:5px solid', 'border-top:2px solid')
        add(.05, 'box-sizing:border-box')
        add(.07, 'font-size:10px', 'font-size:24px', 'font-size:1.5em', 'font-size:small', 'font-weight:bold', 'font-family:monospace')
        add(.05, 'line-height:1', 'line-height:1.5', 'line-height:30px', 'line-height:10px')
        add(.06, 'white-space:nowrap', 'white-space:pre-wrap', 'white-space:pre-line', 'overflow-wrap:break-word', 'word-break:break-all')
        if inner == 'text':
            add(.1, *(f'vertical-align:{w}' for w in ('top', 'bottom', 'middle', 'sub', 'super', 'text-top', 'text-bottom', '5px', '-20%')))
            add(.04, 'position:relative;top:3px')
            return ';'.join(out)
        add(.15, f'width:{length()}', f'max-width:{length()}', f'min-width:{length()}', 'width:min-content', 'width:max-content', 'width:fit-content')
        add(.08, f'height:{length()}', f'max-height:{length()}', f'min-height:{length()}')
        add(.1, 'text-align:center', 'text-align:right', 'text-align:justify', 'text-indent:20px')
        add(.06, 'overflow:hidden', 'overflow:auto', 'display:flow-root')
        add(.05, 'position:relative', 'position:relative;left:5px;top:5px', f'position:absolute;left:{size()}', f'position:absolute;right:{size()};top:{size()}', 'position:absolute')
        if outer != 'flex':
            add(.12, 'float:left', 'float:left', 'float:right')
            add(.05, 'clear:both', 'clear:left')
        else:
            add(.3, 'flex:1', 'flex:2 1 50px', 'flex-grow:1', 'flex-shrink:0', f'flex-basis:{length()}', 'order:1', 'order:-1')
            add(.1, 'align-self:center', 'align-self:flex-start', 'align-self:flex-end', 'align-self:baseline', 'align-self:stretch')
            add(.08, 'margin-left:auto', 'margin-right:auto', 'margin-top:auto', 'margin:auto')
        return ';'.join(out)
    def tag(name, css, inside, attributes=''): return f'<{name}{attributes}' + (f' style="{css}"' if css else '') + f'>{inside}</{name}>'
    def inline(depth):
        kind = chance.random()
        if kind < .6 or depth == 0: return words(chance.randint(1, 6))
        if kind < .8: return tag(some('span', 'b', 'i', 'a', 'code', 'small'), style('text', ''), inlines(depth - 1))
        if kind < .84: return '<br>'
        if kind < .93: return tag('span', 'display:inline-block;' + style('box', ''), blocks(depth - 1) if maybe(.4) else inlines(depth - 1))
        if kind < .96: return f'<canvas width={chance.randint(1, 80)} height={chance.randint(1, 60)}' + some('', ' style="float:left"', ' style="vertical-align:middle"', ' style="max-width:50%"', ' style="width:50px"') + '></canvas>'
        return some('<input type=checkbox>', '<button>ok</button>', '<input size=3>')
    def inlines(depth): return some('', ' ').join(inline(depth) + some('', ' ', ' ') for _ in range(chance.randint(1, 4)))
    def table(depth):
        columns, out = chance.randint(1, 4), ''
        for _ in range(chance.randint(1, 4)):
            row, left = '', columns
            while left > 0:
                span = some(1, 1, 1, 1, 2) if left > 1 else 1
                css = ';'.join(filter(None, [some('', '', '', '', f'width:{length()}'), some('', '', '', '', 'height:50px', 'vertical-align:top', 'vertical-align:bottom', 'vertical-align:baseline'), some('', '', '', 'padding:5px', 'border:1px solid', 'border:4px solid')]))
                row += tag(some('td', 'td', 'td', 'th'), css, blocks(depth - 1) if depth and maybe(.2) else words(chance.randint(0, 4)), (f' colspan={span}' if span > 1 else '') + some('', '', '', '', '', ' rowspan=2'))
                left -= span
            out += tag('tr', some('', '', '', '', 'height:40px'), row)
        css = ';'.join(filter(None, [some('', '', '', 'border-collapse:collapse', 'border-spacing:7px 3px'), some('', '', '', f'width:{length()}'), some('', '', '', '', 'height:150px'), some('', '', '', 'border:2px solid'), some('', '', '', '', '', 'table-layout:fixed')]))
        return tag('table', css, (tag('caption', '', words(3)) if maybe(.1) else '') + out)
    def flex(depth):
        css = some('display:flex;', 'display:flex;', 'display:inline-flex;') + ';'.join(filter(None, [
            some('', '', '', 'flex-direction:column', 'flex-direction:row-reverse', 'flex-direction:column-reverse'), some('', '', '', 'flex-wrap:wrap', 'flex-wrap:wrap', 'flex-wrap:wrap-reverse'),
            some('', '', *(f'justify-content:{w}' for w in ('center', 'flex-end', 'space-between', 'space-around', 'space-evenly', 'start', 'end'))),
            some('', '', *(f'align-items:{w}' for w in ('center', 'flex-end', 'flex-start', 'baseline', 'stretch'))), some('', '', '', '', 'align-content:center', 'align-content:space-between', 'align-content:flex-start'),
            some('', '', '', 'gap:10px', 'gap:5px 15px'), style('box', '')]))
        return tag('div', css, ''.join(block(depth - 1, 'flex') if maybe(.7) else tag('div', style('box', 'flex'), words(chance.randint(0, 5))) for _ in range(chance.randint(1, 5))))
    def block(depth, outer=''):
        kind = chance.random()
        if kind < .45 or depth == 0: return tag(some('p', 'div', 'div', 'h2', 'blockquote'), style('box', outer), inlines(max(depth, 1)) if maybe(.9) else '')
        if kind < .7: return tag('div', style('box', outer), blocks(depth - 1))
        if kind < .78: return tag(some('ul', 'ol'), style('box', outer), ''.join(tag('li', '', blocks(depth - 1) if maybe(.2) else inlines(1)) for _ in range(chance.randint(1, 4))))
        if kind < .87: return table(depth)
        return flex(depth)
    def blocks(depth): return ''.join(block(depth) if maybe(.85) else inlines(depth) for _ in range(chance.randint(1, 4)))
    return (D if maybe(.9) else '') + blocks(chance.randint(1, 3)), some(300, 500, 800, 800, 1100), 600
