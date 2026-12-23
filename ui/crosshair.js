// podgląd celownika w tych samych jednostkach co w grze (1 = jeden piksel przy 1080p), powiększony
const XCOLORS={'#ffffff':'White','#00ff00':'Green','#7fff00':'Yellow green','#dfff00':'Green yellow','#ffff00':'Yellow','#00ffff':'Cyan','#ff00ff':'Pink','#ff0000':'Red'};
function drawCrosshair(cv,x){
  const S=300,Z=4,d=devicePixelRatio||1,c=cv.getContext('2d');cv.width=cv.height=S*d;c.setTransform(d,0,0,d,0,0);
  // trzy tła, żeby było widać, czy celownik nie ginie: jasna ściana, cień, niebo
  [['#c9b698','#b7a283'],['#3d4749','#2c3436'],['#8fb9cf','#aacbd9']].forEach(([a,b],i)=>{const g=c.createLinearGradient(0,0,0,S);g.addColorStop(0,a);g.addColorStop(1,b);c.fillStyle=g;c.beginPath();c.moveTo(i*100+(i?22:0),0);c.lineTo(i*100+100+(i<2?22:0),0);c.lineTo(i*100+100-(i<2?22:0),S);c.lineTo(i*100-(i?22:0),S);c.fill()});
  const col=x.color,m=S/2;
  const box=(l,t,w,h,o)=>{if(w<=0||h<=0||o<=0)return;if(x.outline&&x.outlineOpacity>0){const k=x.outlineWidth*Z;c.globalAlpha=x.outlineOpacity;c.fillStyle='#000';c.beginPath();c.rect(l-k,t-k,w+2*k,h+2*k);c.rect(l,t,w,h);c.fill('evenodd')}c.globalAlpha=o;c.fillStyle=col;c.fillRect(l,t,w,h)};
  for(const p of [x.outer,x.inner]){if(!p.on)continue;const L=p.length*Z,V=(p.vertical??p.length)*Z,T=p.width*Z,O=p.offset*Z,q=T/2;
    box(m-O-L,m-q,L,T,p.opacity);box(m+O,m-q,L,T,p.opacity);box(m-q,m-O-V,T,V,p.opacity);box(m-q,m+O,T,V,p.opacity)}
  if(x.dot){const w=x.dotSize*Z;box(m-w/2,m-w/2,w,w,x.dotOpacity)}
  c.globalAlpha=1;
}
