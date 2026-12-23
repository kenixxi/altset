import sys,io;sys.path.insert(0,'/home/claude/altset/logo')
from make import *
from PIL import Image
from playwright.sync_api import sync_playwright
R='/home/claude/altset/'
a,b,W=lock(word(font(850,72),'ALT'),word(font(800,125),'SET'),gap=9)
open(R+'ui/logo.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W:.1f} 100"><path fill="#e6f5f3" d="{a}"/><path fill="#3fbdb4" d="{b}"/></svg>')
def mark(simple):
    a,b,W=lock(word(font(850,72),'A'),word(font(850,110),'SET'),gap=8)
    if simple: b='M91 0h24v27H91zM91 36.5h24v27H91zM91 73h24v27H91z';W=115
    return f'<path fill="#e6f5f3" d="{a}"/><path fill="#46c4bb" d="{b}"/>',W
def icon(simple,fill):
    p,W=mark(simple);k=fill/W
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><defs><linearGradient id="t" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#14626A"/><stop offset="1" stop-color="#07343A"/></linearGradient></defs><rect x="32" y="32" width="960" height="960" rx="216" fill="url(#t)"/><g transform="translate({512-fill/2:.1f} {512-50*k:.1f}) scale({k:.4f})">{p}</g></svg>'
p,W=mark(True);open(R+'ui/mark.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} 100">{p}</svg>')
open(R+'logo/icon.svg','w').write(icon(False,680));open(R+'logo/icon-small.svg','w').write(icon(True,700))
im={}
with sync_playwright() as q:
    br=q.chromium.launch(executable_path='/usr/bin/google-chrome',args=['--no-sandbox']);g=br.new_page(viewport={'width':1024,'height':1024})
    for n in('icon','icon-small'):
        g.set_content('<style>body{margin:0}svg{display:block}</style>'+open(R+f'logo/{n}.svg').read());im[n]=Image.open(io.BytesIO(g.screenshot(omit_background=True))).convert('RGBA')
    br.close()
im['icon'].save(R+'logo/icon.png')
D=R+'src-tauri/icons/'
sz=lambda s:im['icon-small' if s<=40 else 'icon'].resize((s,s),Image.LANCZOS)
sz(32).save(D+'32x32.png');sz(128).save(D+'128x128.png');sz(256).save(D+'128x128@2x.png');sz(512).save(D+'icon.png')
S=[16,20,24,32,40,48,64,128,256];l=[sz(s) for s in S];l[-1].save(D+'icon.ico',sizes=[(s,s) for s in S],append_images=l[:-1])
