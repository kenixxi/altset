// Zakładka „Game settings”: ustawienia odczytane z głównego konta, edycja i wybór, co i gdzie kopiować.
const KEYS=[['Movement',{forward:'Forward',back:'Back',left:'Left',right:'Right',jump:'Jump',crouch:'Crouch',walk:'Walk',use:'Use'}],
 ['Combat',{fire:'Fire',altfire:'Alternate fire',reload:'Reload',primary:'Primary weapon',secondary:'Sidearm',melee:'Melee',spike:'Spike',next:'Next weapon',prev:'Previous weapon',drop:'Drop weapon',inspect:'Inspect weapon'}],
 ['Abilities',{c:'Ability 1',q:'Ability 2',e:'Signature ability',x:'Ultimate ability'}],
 ['Interface and voice',{map:'Map',bigmap:'Large map',shop:'Buy menu',score:'Scoreboard',ping:'Ping',spray:'Spray',radio:'Radio commands',team:'Team voice',party:'Party voice'}]];
const gameEl=document.getElementById('game');
const PARTS={mouse:'Mouse',crosshair:'Crosshair',keys:'Keybinds',map:'Minimap',sound:'Sound',other:'Interface and everything else'};
const Game={
 tab:'mouse',info:null,saved:null,cur:null,
 load(s){this.info=s;this.saved=s.doc?{values:readDoc(s.doc),parts:Object.fromEntries(Object.keys(PARTS).map(k=>[k,s.parts[k]!==false])),off:[...s.off].sort()}:null;this.cur=this.saved&&clone(this.saved)},
 dirty(){return !!this.cur&&JSON.stringify(this.cur)!==JSON.stringify(this.saved)},
};
const slider=(p,name,lo,hi,st,sub='')=>{const v=at(Game.cur.values,p);return `<label class="set"><span>${name}${sub?`<small>${sub}</small>`:''}</span><span class="sl"><input type="range" data-v="${p}" min="${lo}" max="${hi}" step="${st}" value="${v}" style="--p:${(v-lo)/(hi-lo)*100}%" aria-label="${name}"><input type="number" data-v="${p}" min="${lo}" max="${hi}" step="${st}" value="${v}" aria-label="${name}, value"></span></label>`};
const toggle=(p,name,sub='')=>`<label class="set"><span>${name}${sub?`<small>${sub}</small>`:''}</span><input class="tg" type="checkbox" role="switch" data-v="${p}" ${at(Game.cur.values,p)?'checked':''}></label>`;
const choice=(p,name,o)=>`<label class="set"><span>${name}</span><select data-v="${p}">${Object.entries(o).map(([k,t])=>`<option value="${k}" ${String(at(Game.cur.values,p))===k?'selected':''}>${t}</option>`).join('')}</select></label>`;
const lines=(k,name)=>`<h2>${name}</h2>${toggle(k+'.on','Show')}${slider(k+'.opacity','Opacity',0,1,.01)}${slider(k+'.length','Length',0,k.endsWith('inner')?20:10,1)}${slider(k+'.width','Thickness',0,10,1)}${slider(k+'.offset','Offset',0,k.endsWith('inner')?20:40,1)}`;
const TAB={
 mouse:()=>slider('mouse.sens','Sensitivity',.01,10,.001,'Same as “Sensitivity: Aim” in the game')+slider('mouse.scoped','Scoped sensitivity multiplier',.01,3,.001)+slider('mouse.ads','ADS sensitivity multiplier',.01,3,.001)+toggle('mouse.invert','Invert mouse'),
 crosshair:()=>`<div class="xh"><div><h2>General</h2><div class="set"><span>Color</span><div class="sw">${Object.entries(XCOLORS).map(([k,n])=>`<button type="button" data-color="${k}" style="background:${k}" aria-label="${n}" title="${n}" aria-pressed="${Game.cur.values.crosshair.color===k}"></button>`).join('')}<input type="color" data-custom value="${Game.cur.values.crosshair.color}" aria-label="Custom color" title="Custom color" class="${XCOLORS[Game.cur.values.crosshair.color]?'':'on'}"></div></div>${toggle('crosshair.outline','Outlines')}${slider('crosshair.outlineOpacity','Outline opacity',0,1,.01)}${toggle('crosshair.dot','Center dot')}${slider('crosshair.dotOpacity','Center dot opacity',0,1,.01)}${slider('crosshair.dotSize','Center dot thickness',1,6,1)}${lines('crosshair.inner','Inner lines')}${lines('crosshair.outer','Outer lines')}</div><aside><canvas id="xh" role="img" aria-label="Crosshair preview"></canvas><p>Shown at 4× on a light, dark and sky background.</p></aside></div>`,
 keys:()=>`<div class="keys">${KEYS.map(([t,k])=>`<div><h2 style="margin:16px 0 2px">${t}</h2>${Object.entries(k).map(([id,n])=>`<div class="set"><span>${n}</span><button type="button" class="key" data-key="${id}" aria-label="${n}: ${esc(keyLabel(Game.cur.values.keys[id]))}">${esc(keyLabel(Game.cur.values.keys[id]))}</button></div>`).join('')}</div>`).join('')}</div>`,
 map:()=>choice('map.rotate','Rotation',{true:'Rotate',false:'Fixed'})+choice('map.fixed','Fixed orientation',{true:'Always the same',false:'Based on side'})+toggle('map.centered','Keep player centered')+slider('map.size','Minimap size',.8,1.2,.01)+slider('map.zoom','Minimap zoom',.7,1,.01)+toggle('map.cones','Minimap vision cones')+choice('map.names','Map region names',{0:'Never',1:'Only during the buy phase',2:'Always'}),
 sound:()=>slider('sound.master','Overall volume',0,100,1)+slider('sound.sfx','Sound effects',0,100,1)+slider('sound.voice','Agent voice-over',0,100,1)+slider('sound.music','Music',0,100,1)+slider('sound.chat','Voice chat',0,100,1)+toggle('sound.hrtf','HRTF')+toggle('sound.mute','Mute music when the game is in the background'),
 copy:()=>{const acc=App.accounts.filter(a=>a.id!==App.main);return `<h2 style="margin-top:8px">What to copy</h2>${Object.entries(PARTS).map(([k,n])=>`<label class="pick"><span>${n}</span><input class="tg" type="checkbox" role="switch" data-part="${k}" ${Game.cur.parts[k]?'checked':''}></label>`).join('')}<h2 style="margin-top:28px">Which accounts get it</h2>${acc.length?acc.map(a=>`<label class="pick">${badge(a.rank)}<span>${who(a)}<small>${esc(a.note)||rankName(a.rank)}</small></span><input class="tg" type="checkbox" role="switch" data-target="${a.id}" ${Game.cur.off.includes(a.id)?'':'checked'}></label>${Game.info.own.includes(a.id)?`<div class="own">${Game.info.restore.includes(a.id)?'Gets its own settings back at the next sign-in.':`ALTSET kept the settings this account had before. <button class="link" data-do="gs-restore" data-id="${a.id}">Put them back</button>`}</div>`:''}`).join(''):'<p style="margin-top:8px">Add a second account to have somewhere to copy to.</p>'}`},
};
let rec=null;
const colors=()=>{const c=Game.cur.values.crosshair.color,p=gameEl.querySelector('[data-custom]');gameEl.querySelectorAll('[data-color]').forEach(x=>x.setAttribute('aria-pressed',x.dataset.color===c));p.value=c;p.classList.toggle('on',!XCOLORS[c])};
function renderGame(){
 rec=null;const el=gameEl,main=App.accounts.find(a=>a.id===App.main),i=Game.info;
 if(!Game.cur){el.innerHTML=`<div class="empty"><img src="logo.svg" alt="ALTSET"><h1>One setup on every account</h1>${
  !App.accounts.length?'<p>Add your accounts first. Then pick the main one and its game settings follow you to the others.</p><button class="btn go" data-do="add">Add account</button>':
  !main?`<p>Pick your main account. ALTSET reads its game settings and copies them to the others when you sign in.</p><div class="choose">${App.accounts.map(a=>`<button class="btn" data-do="main" data-id="${a.id}">${badge(a.rank)}${who(a)}</button>`).join('')}</div>`:
  `<p><b>${who(main)}</b> is your main account. Sign in to it once and ALTSET reads its game settings. You check and confirm them here before anything gets copied.</p><div class="choose"><button class="btn go" data-do="login" data-id="${main.id}">Sign in to ${esc(main.name)}</button><button class="btn" data-do="gs-read">I’m signed in, read them</button></div>`}</div>`;return}
 const top=el.querySelector('.body')?.scrollTop||0;
 const state=!i.confirmed?'Look through them and confirm. Nothing gets copied before that.':i.waiting?`Your changes reach ${esc(main?.name)} the next time you sign in to it with the game closed.`:'They copy to your other accounts when you sign in to them.';
 el.innerHTML=`<div class="gs"><header><div><h1>Game settings</h1><p>From ${main?who(main):'your main account'}, read ${ago(i.read_at)}. ${state}</p></div><button class="btn bare" data-do="gs-read" title="Read again from ${esc(main?.name)}">${I.ref}Read again</button>${i.confirmed?'':'<button class="btn go" data-do="gs-confirm">Confirm settings</button>'}</header>
 <div class="tabs" role="tablist">${Object.entries({mouse:'Mouse',crosshair:'Crosshair',keys:'Keybinds',map:'Minimap',sound:'Sound',copy:'Copy to'}).map(([k,n])=>`<button role="tab" data-tab="${k}" aria-selected="${Game.tab===k}">${n}</button>`).join('')}</div><div class="body" role="tabpanel">${TAB[Game.tab]()}</div><div class="save" id="gsave"></div></div>`;
 el.querySelector('.body').scrollTop=top;gameSync();
}
function gameSync(){
 const b=document.getElementById('gsave');if(!b)return;const d=Game.dirty();b.hidden=!d;
 b.innerHTML=d?`<span>You have unsaved changes.</span><button class="btn bare" data-do="gs-undo">Undo changes</button><button class="btn go" data-do="gs-save">Save changes</button>`:'';
 const go=document.querySelector('[data-do=gs-confirm]');if(go)go.hidden=d;
 const x=document.getElementById('xh');if(x)drawCrosshair(x,Game.cur.values.crosshair);
 const k=Game.cur.values.keys,n={};Object.values(k).forEach(v=>v!=='None'&&(n[v]=(n[v]||0)+1));
 document.querySelectorAll('.key').forEach(e=>{const dup=n[k[e.dataset.key]]>1;e.classList.toggle('dup',dup);e.title=dup?'This key is bound more than once':''});
}
async function saveGame(confirm){
 const c=Game.cur,doc=JSON.stringify(c.values)===JSON.stringify(Game.saved.values)?null:writeDoc(Game.info.doc,Game.saved.values,c.values);
 let msg;try{msg=await call('save_settings',{doc,parts:c.parts,off:c.off,confirm:!!confirm})}catch(e){msg=e}
 take(await call('state'),true);renderGame();toast(msg)}
gameEl.addEventListener('input',e=>{const t=e.target,p=t.dataset.v;
 if(t.dataset.part){Game.cur.parts[t.dataset.part]=t.checked;return gameSync()}
 if(t.dataset.target){const s=new Set(Game.cur.off);t.checked?s.delete(t.dataset.target):s.add(t.dataset.target);Game.cur.off=[...s].sort();return gameSync()}
 if(t.dataset.custom!==undefined){Game.cur.values.crosshair.color=t.value;colors();return gameSync()}
 if(!p)return;let v=t.type==='checkbox'?t.checked:t.tagName==='SELECT'?JSON.parse(t.value):t.value;
 if(t.type==='range'||t.type==='number'){if(t.value===''||isNaN(+v))return;v=Math.min(+t.max,Math.max(+t.min,+v));const w=t.closest('.sl'),r=w.querySelector('[type=range]'),n=w.querySelector('[type=number]');if(t!==r)r.value=v;if(t!==n)n.value=v;r.style.setProperty('--p',(v-r.min)/(r.max-r.min)*100+'%')}
 put(Game.cur.values,p,v);gameSync()});
gameEl.addEventListener('change',e=>{const t=e.target;if(t.type==='number'&&t.dataset.v)t.value=at(Game.cur.values,t.dataset.v)});
gameEl.addEventListener('click',e=>{const b=e.target.closest('button');if(!b||rec)return;
 if(b.dataset.tab){Game.tab=b.dataset.tab;gameEl.querySelector('.body').scrollTop=0;renderGame();gameEl.querySelector(`[data-tab=${Game.tab}]`).focus()}
 if(b.dataset.color){Game.cur.values.crosshair.color=b.dataset.color;colors();gameSync()}
 if(b.dataset.key){rec=b;b.classList.add('rec');b.textContent='Press…'}});
const endRec=v=>{const b=rec;rec=null;if(v)Game.cur.values.keys[b.dataset.key]=v;b.classList.remove('rec');b.textContent=keyLabel(Game.cur.values.keys[b.dataset.key]);gameSync()};
addEventListener('keydown',e=>{if(!rec)return;e.preventDefault();e.stopPropagation();if(e.key==='Escape')return endRec();const k=riotKey(e.code);if(k)endRec(k)},true);
addEventListener('mousedown',e=>{if(!rec)return;e.preventDefault();e.stopPropagation();const b=rec;const v=MOUSE[e.button];endRec(v);if(e.button===0)addEventListener('click',x=>x.stopPropagation(),{capture:true,once:true})},true);
addEventListener('contextmenu',e=>{if(!e.target.closest('input:not([type=range])'))e.preventDefault()});
addEventListener('wheel',e=>{if(!rec)return;e.preventDefault();endRec(e.deltaY<0?'MouseScrollUp':'MouseScrollDown')},{capture:true,passive:false});
