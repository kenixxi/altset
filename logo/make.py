# składa logo z liter Archivo zamienionych na krzywe
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen
import sys
def font(w,s): return instantiateVariableFont(TTFont('/home/claude/altset/ui/fonts/archivo.woff2'),{'wght':w,'wdth':s})
def word(f,t,track=0):
    gs=f.getGlyphSet();cm=f.getBestCmap();x=0;p=[]
    for c in t:
        g=gs[cm[ord(c)]];p.append((g,x));x+=g.width+track
    b=[1e9,1e9,-1e9,-1e9]
    for g,x in p:
        q=BoundsPen(gs);g.draw(q);l,bo,r,to=q.bounds;b=[min(b[0],l+x),min(b[1],bo),max(b[2],r+x),max(b[3],to)]
    return gs,p,b
def path(w,m):
    gs,p,_=w;pen=SVGPathPen(gs,ntos=lambda v:f'{v:.1f}'.rstrip('0').rstrip('.'))
    for g,x in p:
        a,b,c,d,e,f=m;g.draw(TransformPen(pen,(a,b,c,d,e+a*x,f+b*x)))
    return pen.getCommands()
def lock(big,small,H=100,gap=9):
    """ALT prosto (wysokość H), SET obrócony o 90 stopni, długość = H"""
    b=big[2];s=H/(b[3]-b[1]);A=path(big,(s,0,0,-s,-b[0]*s,b[3]*s));wA=(b[2]-b[0])*s
    c=small[2];k=H/(c[2]-c[0]);x0=wA+gap
    # czytany z dołu do góry
    S=path(small,(0,-k,-k,0,x0+c[3]*k,H+c[0]*k));return A,S,x0+(c[3]-c[1])*k
