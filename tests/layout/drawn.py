"""Pages with everything that the random ones of paint_chromium.py lack, mostly letters. Ours are others than those of Chromium, so somebody has looked at the pictures instead,
and then only sums of them were kept. Usage: drawn.py PROGRAM FOLDER   writes drawn.txt, and the pictures into the folder. Look at them before you keep a new drawn.txt."""
import json, os, sys, zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint import paint, save

W, H = 420, 300
TALL = '<div style="height:900px;background:linear-gradient(#cde,#fff)">tall</div>'
# A page, and then how far it is scrolled, and what paint.pwny does before
PAGES = [
    ('<h1>Letters</h1><p style="text-decoration:underline">under gjy <b style="text-decoration:overline">over</b> <s>through</s> <i>italic</i> <a href=x>link</a> <u style="text-decoration-style:wavy">wavy</u><p style="font-size:30px;text-decoration:underline overline line-through">all three<p style="letter-spacing:5px;color:#a0f8">apart <small>small</small><sup>up</sup>',),
    ('<style>p{margin:6px;padding:6px;width:203px}</style>' + ''.join(f'<p style="border:{w}px {s} #06c">{s} {w}' for s in ('dashed', 'dotted') for w in (1, 3, 8)),),
    ('<style>p{margin:6px;padding:3px;width:203px;border-radius:12px}</style>' + ''.join(f'<p style="border:{w}px {s} {c}">{s} {c}' for s, w, c in [('inset', 4, '#800000'), ('outset', 4, '#004000'), ('ridge', 7, '#404040'), ('groove', 7, '#000080'), ('double', 5, '#000')]),),
    ('<fieldset><legend>A legend</legend>inside</fieldset><fieldset style="border:12px solid #c80"><legend style="font-size:30px;margin-left:40px">Large</legend>inside</fieldset>',),
    ('<ul><li>one<li>two<ul><li>circle<ul><li>square</ul></ul></ul><ol start=9><li>nine<li>ten</ol><details open><summary>open</summary>a</details><details><summary>closed</summary>b</details>',),
    ('<input value="a field"> <input type=checkbox checked> <input type=checkbox> <input type=radio checked> <input type=radio> <button>Press</button><p><select><option>Choice</select> <input type=range> <input type=color value="#ff8800"><p><textarea rows=3>two\nlines</textarea> <progress value=.4></progress> <meter value=.7></meter><p><img width=90 height=40 alt="a picture"> <input placeholder=nothing> <input type=password value=secret>',),
    ('<div style="width:120px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">a line that is too long</div><div style="width:70px;border:1px solid">hyphen&shy;ated wonder&shy;ful</div><pre>kept   spaces\n\ttab</pre><p style="text-align:justify;width:180px">justified text that needs more than one line to be seen</p>',),
    ('<div style="width:150px;height:80px;overflow:auto;border:3px solid #444"><p style="width:400px;height:200px;background:#fd8">wide and high <a href=x>link</a></div><div style="width:150px;height:60px;overflow-y:scroll;border:1px solid">short</div>' + TALL, 0, 0, 1),
    ('<div style="width:150px;height:80px;overflow:auto;border:3px solid #444"><p style="width:400px;height:200px;background:#fd8">wide and high <a href=x>link</a></div>' + TALL, 0, 30),
    ('<div style="position:fixed;right:10px;top:10px;background:#8f8;padding:5px">fixed</div><div style="position:sticky;top:20px;background:#f88">sticky</div><p>text' + TALL + '<div style="position:absolute;top:150px;left:50px;background:#ccf;opacity:.5">half <b style="background:red">red</b></div>', 0, 120),
    ('<div style="width:900px;height:900px;background:#ffe;border:9px ridge #c80">wide</div><p style="position:fixed;left:100px;top:100px">fixed', 200, 333),
    ('<p>find these words <b>and bold ones</b><p>chosen text here<p style="font-size:30px">large letters<p style="width:80px">some that go on in lines', 0, 0, 4),
    ('<div style="opacity:.5;width:200px"><p style="background:#f00">one<p style="background:#00f;margin-top:-25px;color:#fff">two over one</div><p style="opacity:.3;background:#0a0;width:100px">alone', 0, 0, 2),
    ('<table border=1><caption>A caption</caption><tr><th>head<th>head<tr><td>a<td rowspan=2>b<tr><td>c</table><table style="border-collapse:collapse"><tr><td style="border:3px solid red">a<td style="border:1px solid blue">b<tr><td style="border:5px double green">c<td style="border:2px dashed #888">d</table>',),
    ('<body style="background:#246;color:#fff"><span style="background:#c60;border:2px solid #fff;padding:2px;border-radius:6px">a part of a line that goes on and on, so that it has more than one line</span><p><span style="visibility:hidden">hidden</span> seen <span style="color:transparent">clear</span><hr><hr style="border:0;height:5px;background:#fa0">',),
]

if __name__ == '__main__':
    cases = [(page[0], W, H, *(page[1:] + (0, 0, 0))[:3]) for page in PAGES]
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'drawn.txt'), 'w') as out:
        for i, (case, (full, _, _, dots)) in enumerate(zip(cases, paint(sys.argv[1], [(('<!doctype html>' + c[0]).encode(), *c[1:]) for c in cases]))):
            assert not full
            save(f'{sys.argv[2]}/{i:02}.ppm', W, H, dots)
            out.write(json.dumps(dict(page='<!doctype html>' + case[0], width=W, height=H, across=case[3], down=case[4], what=case[5], sum=zlib.crc32(dots))) + '\n')
