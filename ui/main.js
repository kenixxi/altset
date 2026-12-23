const T=window.__TAURI__;
const call=(c,a)=>T.core.invoke(c,a);
const $=id=>document.getElementById(id);
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const RANKS=['Iron','Bronze','Silver','Gold','Platinum','Diamond','Ascendant','Immortal'];
const App={accounts:[],main:'',options:{},max:10,sel:null,login:null,refreshing:false,warn:''};
const tierName=t=>t===27?'Radiant':t>=3&&t<27?`${RANKS[Math.floor(t/3)-1]} ${t%3+1}`:'Unranked';
const rankName=r=>r?tierName(r.tier):'Rank unknown';
const none='<span class="none"><svg viewBox="0 0 40 40"><path d="M20 3l14 8v18l-14 8-14-8V11z"/><path d="M15 20h10"/></svg></span>';
const badge=(r,c='')=>r&&r.tier>2?`<img class="${c}" src="ranks/${r.tier}.png" alt="">`:none.replace('none"',`none ${c}"`);
const who=a=>`${esc(a.name)}<i style="font-style:normal;color:var(--dim)">#${esc(a.tag)}</i>`;
const ago=t=>{if(!t)return'';const m=Math.floor((Date.now()/1000-t)/60);return m<1?'just now':m<60?`${m} min ago`:m<1440?`${Math.floor(m/60)} h ago`:m<2880?'yesterday':`${Math.floor(m/1440)} days ago`};
const delta=r=>r?.change?`<span class="${r.change>0?'up':'down'}">${r.change>0?'+':'−'}${Math.abs(r.change)}</span>`:'';
const pct=r=>r&&r.tier>2?(r.tier>=24?100:Math.max(0,Math.min(100,r.rr))):0;
let tt;function toast(m){const e=$('toast');e.textContent=m;e.classList.add('on');clearTimeout(tt);tt=setTimeout(()=>e.classList.remove('on'),3600)}
const I={star:'<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 1.800l1.900 3.900 4.300.6-3.100 3 .7 4.300L8 11.600l-3.800 2 .7-4.300-3.100-3 4.300-.6z"/></svg>',plus:'<svg viewBox="0 0 16 16"><path d="M8 3v10M3 8h10"/></svg>',ref:'<svg viewBox="0 0 16 16"><path d="M13.500 8A5.500 5.500 0 1 1 11.700 4M12 1.500V4.500H9"/></svg>'};

function renderAccounts(){
 const el=$('accounts'),n=App.accounts.length;
 if(!n){el.innerHTML=`<div class="empty"><img src="logo.svg" alt="ALTSET"><h1>Add your first account</h1><p>Enter the username, password, Riot ID and tag once. After that, signing in takes one click. Windows encrypts the password and it never leaves this PC.</p><button class="btn go" data-do="add">Add account</button></div>`;return}
 const a=App.accounts.find(x=>x.id===App.sel)||App.accounts[0];App.sel=a.id;const r=a.rank,L=App.login,mine=L?.id===a.id;
 const top=el.scrollTop,same=el.dataset.sel===a.id;el.dataset.sel=a.id;
 const facts=[r?.peak&&`peak ${tierName(r.peak)}`,a.level&&`level ${a.level}`,r&&`rank checked ${ago(r.updated)}`].filter(Boolean).join(', ').replace(/^./,c=>c.toUpperCase());
 el.innerHTML=`<div class="hero">${a.card?`<div class="art" style="background-image:url(https://media.valorant-api.com/playercards/${encodeURIComponent(a.card)}/wideart.png)"></div>`:''}${badge(r,'badge')}
 <div class="id"><div class="who" title="${esc(a.name)}#${esc(a.tag)}"><span>${esc(a.name)}</span><i>#${esc(a.tag)}</i></div>${mine?`<div class="stage" role="status"><span>${esc(L.text)}</span></div>`:`<div class="rk">${rankName(r)}${r&&r.tier>2?`<span>${r.rr} RR ${delta(r)}</span>`:''}</div>${r&&r.tier>2?`<div class="meter"><u style="width:${pct(r)}%"></u></div>`:''}<div class="sub">${esc(facts||(a.note||'The rank shows up after the first sign-in.'))}</div>`}</div>
 <div class="act">${mine?'<button class="btn" data-do="cancel">Cancel</button>':`<button class="btn go" data-do="login" data-id="${a.id}" ${L?'disabled':''}>Sign in</button><button class="btn bare" data-do="edit" data-id="${a.id}">Edit account</button>${a.id===App.main?`<span class="ismain">${I.star}Main account</span>`:`<button class="btn bare" data-do="main" data-id="${a.id}" title="Copy game settings from this account">Set as main</button>`}`}</div></div>
 <div class="head"><h2>All accounts<small>${n} of ${App.max}</small></h2><button class="btn bare ${App.refreshing?'spin':''}" data-do="refresh" ${App.refreshing?'disabled':''}>${I.ref}${App.refreshing?'Refreshing':'Refresh ranks'}</button><button class="btn" data-do="add" ${n>=App.max?'disabled title="You have reached the account limit"':''}>${I.plus}Add account</button></div>
 ${App.warn?`<div class="warn">${esc(App.warn)}</div>`:''}
 <ul class="rows" role="listbox" aria-label="Accounts">${App.accounts.map(x=>`<li class="row" role="option" tabindex="0" data-row="${x.id}" aria-selected="${x.id===a.id}">${badge(x.rank)}<div class="nm"><b>${who(x)}${x.id===App.main?`<span class="star" title="Main account">${I.star}</span>`:''}</b><small>${esc(x.note)||(x.last_login?'Last sign-in '+ago(x.last_login):'Not signed in yet')}</small></div><span class="rn">${rankName(x.rank)}</span><div class="rr">${x.rank&&x.rank.tier>2?`<div class="meter"><u style="width:${pct(x.rank)}%"></u></div><span>${x.rank.rr} RR</span>`:''}</div><button class="btn" data-do="login" data-id="${x.id}" ${L?'disabled':''} aria-label="Sign in ${esc(x.name)}">Sign in</button></li>`).join('')}</ul>`;
 if(same){el.scrollTop=top;const b=el.querySelector('.badge');if(b)b.style.animation='none'}
}
function renderApp(){
 const o=App.options;
 $('app').innerHTML=`<div class="pad"><h1>App</h1>
 <label class="set"><span>Start VALORANT after signing in<small>When off, ALTSET stops at the Riot Client.</small></span><input class="tg" type="checkbox" role="switch" id="o-launch" ${o.launch_game?'checked':''}></label>
 <label class="set"><span>Riot Client location<small>Only needed if ALTSET can’t find it on its own.</small></span><input id="o-path" value="${esc(o.riot_path)}" placeholder="${esc(o.found_path||'C:\\Riot Games\\Riot Client\\RiotClientServices.exe')}" spellcheck="false"></label>
 <h2>Ranks</h2><p>ALTSET reads ranks when you sign in, while you play and when you close the game. Keep it open to stay up to date. An account needs one sign-in through ALTSET before its rank shows up.</p><h2>Your passwords</h2><p>Windows encrypts them and the file stays on this PC. It can’t be opened on another PC or by another Windows user. ALTSET only types a password into the Riot sign-in window and sends it nowhere else.</p>
 <h2>About</h2><p>ALTSET ${esc(App.version)}, made by KeniX. ALTSET isn’t endorsed by Riot Games and doesn’t reflect the views or opinions of Riot Games. Rank and card artwork belongs to Riot Games.</p></div>`;
}
const RENDER={accounts:renderAccounts,game:renderGame,app:renderApp};
function page(p){document.querySelectorAll('nav button').forEach(b=>b.dataset.page===p?b.setAttribute('aria-current','page'):b.removeAttribute('aria-current'));for(const k in RENDER)$(k).hidden=k!==p;RENDER[p]()}
const current=()=>Object.keys(RENDER).find(k=>!$(k).hidden);
function take(s,fresh){const g=!fresh&&Game.dirty();Object.assign(App,{accounts:s.accounts,main:s.main,options:s.options,max:s.max,version:s.version});if(!g)Game.load(s.settings)}
async function reload(){take(await call('state'));RENDER[current()]()}

const REG={eu:'Europe',na:'North America',latam:'Latin America',br:'Brazil',ap:'Asia Pacific',kr:'Korea'};
async function form(id){
 const a=App.accounts.find(x=>x.id===id),login=a?await call('account_login',{id}):'';
 $('dlg').innerHTML=`<h1>${a?'Edit account':'Add account'}</h1>${a?'':'<p>Windows encrypts the password. It stays on this PC.</p>'}<form method="dialog" novalidate>
 <div class="two"><label class="f">Riot ID<input name="name" value="${esc(a?.name)}" maxlength="40" autocomplete="off" spellcheck="false" placeholder="Name"></label><label class="f">Tag<input name="tag" value="${esc(a?.tag)}" maxlength="12" autocomplete="off" spellcheck="false" placeholder="EUW"></label></div>
 <label class="f">Riot username<input name="login" value="${esc(login)}" autocomplete="off" spellcheck="false"></label>
 <label class="f">Password<input name="password" type="password" autocomplete="new-password" placeholder="${a?'Unchanged':''}">${a?'<em>A saved password can’t be shown. Enter a new one if you changed it.</em>':''}</label>
 <div class="two" style="grid-template-columns:1fr 1fr"><label class="f">Note<input name="note" value="${esc(a?.note)}" maxlength="40" autocomplete="off" placeholder="e.g. main, smurf"></label><label class="f">Region<select name="region">${Object.entries(REG).map(([k,n])=>`<option value="${k}" ${(a?.region||'eu')===k?'selected':''}>${n}</option>`).join('')}</select></label></div>
 <div class="err" role="alert"></div><div class="end">${a?`<button type="button" class="btn bad" data-do="del" data-id="${id}">Delete account</button>`:''}<button type="button" class="btn bare" data-do="close">Cancel</button><button class="btn go">${a?'Save changes':'Add account'}</button></div></form>`;
 const f=$('dlg').querySelector('form');
 // nick wklejony razem z tagiem rozdziel sam
 f.name.addEventListener('input',()=>{const i=f.elements.name.value.lastIndexOf('#');if(i>0){f.elements.tag.value=f.elements.name.value.slice(i+1).trim();f.elements.name.value=f.elements.name.value.slice(0,i).trim();f.elements.tag.focus()}});
 f.addEventListener('input',()=>f.querySelector('.err').textContent='');f.onsubmit=async e=>{e.preventDefault();const v=Object.fromEntries(new FormData(f));const err=f.querySelector('.err');
  const miss=['name','tag','login',...(a?[]:['password'])].find(k=>!v[k].trim());
  if(miss){err.textContent={name:'Enter the Riot ID.',tag:'Enter the tag, without the #.',login:'Enter the Riot username.',password:'Enter the password.'}[miss];f.elements[miss].focus();return}
  try{const nid=await call('save_account',{id:id||null,...v,password:v.password||null});f.elements.password.value='';$('dlg').close();App.sel=nid;await reload();toast(a?'Changes saved':'Account added')}catch(x){err.textContent=x}};
 $('dlg').showModal();f.elements[a?'login':'name'].focus();
}
function ask(h,p,yes,cls){return new Promise(ok=>{const d=$('dlg');d.innerHTML=`<h1>${h}</h1><p>${p}</p><div class="end" style="margin-top:22px"><button class="btn bare" value="0">Cancel</button><button class="btn ${cls}" value="1">${yes}</button></div>`;let r=false;d.querySelectorAll('button').forEach(b=>b.onclick=()=>{r=b.value==='1';d.close()});d.addEventListener('close',()=>ok(r),{once:true});if(!d.open)d.showModal()})}
async function login(id,force=false){
 if(App.login)return;App.sel=id;App.login={id,text:'Getting the Riot Client ready'};page('accounts');$('accounts').scrollTop=0;
 try{await call('login',{id,force})}catch(e){App.login=null;renderAccounts();
  if(e==='GAME_RUNNING'){if(await ask('A game is running','Switching accounts closes VALORANT or League. If you are in a match, you will leave it.','Close game and sign in','go'))login(id,true)}else toast(e)}
}
async function refresh(){if(App.refreshing)return;App.refreshing=true;App.warn='';RENDER[current()]();try{App.warn=await call('refresh_ranks')||''}catch(e){App.warn=e}App.refreshing=false;await reload()}
const DO={add:()=>form(),edit:b=>form(b.dataset.id),login:b=>login(b.dataset.id),cancel:()=>call('cancel_login'),refresh,close:()=>$('dlg').close(),
 del:async b=>{const a=App.accounts.find(x=>x.id===b.dataset.id);if(await ask(`Delete ${esc(a.name)}?`,'The account and its password will be removed from ALTSET. Your Riot account stays as it is.','Delete account','bad')){await call('delete_account',{id:a.id});await reload();toast('Account deleted')}},
 update:async b=>{if(Game.dirty()&&!await ask('Unsaved game settings','Updating restarts ALTSET and drops the changes you haven’t saved.','Update anyway','go'))return;b.disabled=true;b.textContent='Updating';try{await call('install_update')}catch(x){b.disabled=false;b.textContent='Update now';throw x}},
 main:async b=>{const a=App.accounts.find(x=>x.id===b.dataset.id);if(Game.info?.doc&&!await ask(`Make ${esc(a.name)} the main account?`,'ALTSET will read its game settings and ask you to confirm them before copying them anywhere.','Set as main','go'))return;
  await call('set_main',{id:a.id});take(await call('state'),true);RENDER[current()]();toast(Game.info.doc?`Settings read from ${a.name}. Confirm them in Game settings`:`${a.name} is now the main account`)},
 'gs-read':async b=>{if(Game.dirty()&&!await ask('Drop unsaved changes?','Reading again replaces what you changed here.','Read again','go'))return;b.disabled=true;try{await call('read_settings');toast('Settings read')}finally{take(await call('state'),true);renderGame()}},
 'gs-restore':async b=>{toast(await call('restore_settings',{id:b.dataset.id}));take(await call('state'),true);renderGame()},
 'gs-undo':()=>{Game.cur=clone(Game.saved);renderGame()},'gs-save':()=>saveGame(),'gs-confirm':()=>saveGame(true)};
document.addEventListener('click',async e=>{const b=e.target.closest('button'),r=e.target.closest('[data-row]');
 if(b?.dataset.page)return page(b.dataset.page);
 if(b?.dataset.win)return T.window.getCurrentWindow()[b.dataset.win]();
 if(b?.dataset.do){try{await DO[b.dataset.do](b)}catch(x){toast(String(x))}return}
 if(r){App.sel=r.dataset.row;renderAccounts()}});
document.addEventListener('dblclick',e=>{const r=e.target.closest('[data-row]');if(r&&!e.target.closest('button'))login(r.dataset.row)});
document.addEventListener('keydown',e=>{const r=e.target.closest?.('[data-row]');if(!r||e.target.closest('button'))return;
 if(e.key==='Enter'||e.key===' '){e.preventDefault();App.sel=r.dataset.row;renderAccounts();$('accounts').querySelector(`[data-row="${App.sel}"]`).focus()}
 if(e.key==='ArrowDown'||e.key==='ArrowUp'){e.preventDefault();(e.key==='ArrowDown'?r.nextElementSibling:r.previousElementSibling)?.focus()}});
$('app').addEventListener('change',async e=>{const p=e.target.id==='o-launch'?{launch_game:e.target.checked}:e.target.id==='o-path'?{riot_path:e.target.value.trim()}:null;if(p)try{await call('save_options',{patch:p});take(await call('state'));toast('Saved')}catch(x){toast(x)}});
// nowa wersja pobrana w tle, czeka na kliknięcie
function showUpdate(v){if(!v)return;const e=$('upd');e.hidden=false;e.innerHTML=`<b>Update ready</b><span>ALTSET ${esc(v)} is downloaded. It installs in a few seconds and reopens.</span><button class="btn go" data-do="update">Update now</button>`}
T.event.listen('update',({payload:v})=>{showUpdate(v);toast(`ALTSET ${v} is ready to install`)});
// ustawienia głównego konta zmieniły się w grze
T.event.listen('settings',async()=>{take(await call('state'));if(current()==='game'&&!Game.dirty()&&!rec)renderGame()});
// ranga zapisana w tle
T.event.listen('ranks',async()=>{if(current()!=='accounts')return take(await call('state'));const f=document.activeElement?.closest('[data-row]')?.dataset.row,b=document.activeElement?.closest('.row button');await reload();if(f&&!$('dlg').open){const r=$('accounts').querySelector(`[data-row="${f}"]`);(b?r?.querySelector('button'):r)?.focus()}});
T.event.listen('login',async({payload:p})=>{
 if(p.kind==='stage'){App.login={id:p.id,text:p.text};if(current()==='accounts')renderAccounts();return}
 App.login=null;await reload();if(p.text)toast(p.text)});
(async()=>{try{await reload()}catch(e){toast(String(e))}T.window.getCurrentWindow().show();showUpdate(await call('update_ready').catch(()=>null))})();
