// Dokument ustawień Valoranta <-> wartości pokazywane w oknie.
// Riot zapisuje tylko to, co różni się od domyślnych, więc brak wpisu znaczy wartość domyślną z tej tabeli.
// Nazwy i domyślne za projektem ValorantCM (MIT, © 2026 ItzRxg3).
const ARR={Float:'floatSettings',Bool:'boolSettings',Int:'intSettings',String:'stringSettings'};
// ścieżka w oknie: [typ, nazwa u Riota, domyślna, mnożnik]
const FIELD={
 'mouse.sens':['Float','MouseSensitivity',1],'mouse.scoped':['Float','MouseSensitivityZoomed',1],'mouse.ads':['Float','MouseSensitivityADS',1],'mouse.invert':['Bool','MouseInverted',false],
 'map.rotate':['Bool','MinimapRotates',true],'map.fixed':['Bool','MinimapFixedRotation',false],'map.centered':['Bool','MinimapTranslates',true],'map.size':['Float','MinimapSize',1.1],'map.zoom':['Float','MinimapZoom',.9],'map.cones':['Bool','EnableMinimapVisionCones',true],'map.names':['Int','MegamapCalloutVisibility',2],
 'sound.master':['Float','OverallVolume',1,100],'sound.sfx':['Float','SoundEffectsVolume',1,100],'sound.voice':['Float','VoiceOverVolume',1,100],'sound.music':['Float','AllMusicOverallVolume',1,100],'sound.chat':['Int','VoiceVolume',72],'sound.hrtf':['Bool','EnableHRTF',false],'sound.mute':['Bool','MuteMusicOnAppWindowDeactivate',false],
 // celownik: gra rysuje go z tych wpisów, a w liście profili trzyma kopię pod ścieżką z ostatniej kolumny
 'crosshair.outline':['Bool','CrosshairHasOutline',true,1,'bHasOutline'],'crosshair.outlineOpacity':['Float','CrosshairOutlineOpacity',.5,1,'outlineOpacity'],
 'crosshair.dot':['Bool','CrosshairDisplayCenterDot',false,1,'bDisplayCenterDot'],'crosshair.dotOpacity':['Float','CrosshairCenterDotOpacity',1,1,'centerDotOpacity'],'crosshair.dotSize':['Float','CrosshairCenterDotSize',2,1,'centerDotSize'],
};
for(const [k,n,o] of [['inner','Inner',[true,.8,6,2,3]],['outer','Outer',[true,.35,2,2,10]]])
 [['on','Bool','ShowLines','bShowLines'],['opacity','Float','Opacity','opacity'],['length','Float','LineLength','lineLength'],['width','Float','LineThickness','lineThickness'],['offset','Float','LineOffset','lineOffset']]
 .forEach(([f,t,r,p],i)=>FIELD[`crosshair.${k}.${f}`]=[t,`Crosshair${n}Lines${r}`,o[i],1,`${k}Lines.${p}`]);
const ACTION={forward:['MoveForward',1,'W'],back:['MoveForward',-1,'S'],left:['MoveRight',-1,'A'],right:['MoveRight',1,'D'],jump:['Jump',0,'SpaceBar'],crouch:['Crouch',0,'LeftControl'],walk:['Walk',0,'LeftShift'],use:['UseObject',0,'F'],
 fire:['PrimaryTrigger',0,'LeftMouseButton'],altfire:['SecondaryTrigger',0,'RightMouseButton'],reload:['Reload',0,'R'],primary:['Activate_Primary',0,'One'],secondary:['Activate_Secondary',0,'Two'],melee:['Activate_Melee',0,'Three'],spike:['Activate_Level',0,'Four'],next:['NextWeapon',0,'MouseScrollUp'],prev:['PrevWeapon',0,'MouseScrollDown'],drop:['DropEquippable',0,'G'],inspect:['Inspect',0,'Y'],
 c:['Activate_GrenadeAbility',0,'C'],q:['Activate_Ability1',0,'Q'],e:['Activate_Ability2',0,'E'],x:['Activate_Ultimate',0,'X'],
 map:['ToggleMap',0,'M'],bigmap:['OpenMegamap',0,'CapsLock'],shop:['ToggleShop',0,'B'],score:['ShowScoreboard',0,'Tab'],ping:['Ping',0,'Z'],spray:['Spray',0,'T'],radio:['OpenCommMenu',0,'Period'],team:['VOICE_TeamPTTAction',0,'V'],party:['VOICE_PartyPTTAction',0,'U']};
const clone=x=>JSON.parse(JSON.stringify(x));
const at=(o,p)=>p.split('.').reduce((a,k)=>a?.[k],o);
const put=(o,p,v)=>{const k=p.split('.'),l=k.pop();k.reduce((a,x)=>a[x]&&typeof a[x]==='object'?a[x]:a[x]={},o)[l]=v};
const round=v=>typeof v==='number'?+v.toFixed(3):v;
const find=(d,t,n)=>(d[ARR[t]]||[]).find(e=>e.settingEnum===`EAres${t}SettingName::${n}`);
const setEntry=(d,t,n,v)=>{const e=find(d,t,n);if(e)e.value=v;else(d[ARR[t]]??=[]).push({settingEnum:`EAres${t}SettingName::${n}`,value:v})};
const hex=c=>'#'+['r','g','b'].map(k=>Math.round(c[k]).toString(16).padStart(2,'0')).join('');
const rgba=h=>({r:parseInt(h.slice(1,3),16),g:parseInt(h.slice(3,5),16),b:parseInt(h.slice(5,7),16),a:255});
const flatColor=s=>{const m=/R=(\d+),G=(\d+),B=(\d+)/.exec(s||'');return m?{r:+m[1],g:+m[2],b:+m[3],a:255}:null};
const toFlat=c=>`(R=${c.r},G=${c.g},B=${c.b},A=${c.a})`;
// lista profili celownika; zwraca też aktualnie wybrany
function profiles(d){try{const all=JSON.parse(find(d,'String','SavedCrosshairProfileData').value);const p=all.profiles[all.currentProfile]||all.profiles[0];return p?.primary?{all,p}:null}catch{return null}}
const isAxis=id=>ACTION[id][1]!==0;
const mapping=(d,id)=>{const [n,s]=ACTION[id];return (d[isAxis(id)?'axisMappings':'actionMappings']||[]).find(m=>m.name===n&&(m.characterName||'None')==='None'&&!m.bindIndex&&(!isAxis(id)||Math.sign(m.scale)===s))};
function readDoc(d){
 const v={mouse:{},map:{},sound:{},keys:{},crosshair:{inner:{},outer:{}}},prof=profiles(d)?.p.primary;
 for(const [path,[t,n,def,mul=1,pp]] of Object.entries(FIELD)){const x=find(d,t,n)?.value??(pp&&prof?at(prof,pp):undefined)??def;put(v,path,typeof x==='number'?round(x*mul):x)}
 const custom=find(d,'Bool','CrosshairUseCustomColor')?.value??prof?.bUseCustomColor;
 const c=custom?flatColor(find(d,'String','CrosshairColorCustom')?.value)||prof?.colorCustom:flatColor(find(d,'String','CrosshairColor')?.value)||prof?.color;
 v.crosshair.color=hex(c||{r:255,g:255,b:255});
 // tych gra nie zapisuje osobno, więc tylko do podglądu
 v.crosshair.outlineWidth=prof?.outlineThickness??1;
 for(const k of ['inner','outer']){const l=prof?.[k+'Lines'];if(l?.bAllowVertScaling)v.crosshair[k].vertical=round(find(d,'Float',`Crosshair${k==='inner'?'Inner':'Outer'}LinesLineLengthVertical`)?.value??l.lineLengthVertical)}
 v.profile=find(d,'String','CrosshairProfileName')?.value||profiles(d)?.p.profileName||'';
 for(const id in ACTION)v.keys[id]=mapping(d,id)?.key??ACTION[id][2];
 return v;
}
// wpisuje do kopii dokumentu tylko te wartości, które naprawdę zmieniono
function writeDoc(doc,before,after){
 const d=clone(doc),pr=profiles(d);let xh=false;
 for(const [path,[t,n,,mul=1,pp]] of Object.entries(FIELD)){const v=at(after,path);if(v===at(before,path))continue;const x=typeof v==='number'?(t==='Int'?Math.round(v/mul):v/mul):v;setEntry(d,t,n,x);if(pp&&pr){put(pr.p.primary,pp,x);xh=true}}
 for(const [k,N] of [['inner','Inner'],['outer','Outer']])if(after.crosshair[k].length!==before.crosshair[k].length&&after.crosshair[k].vertical===undefined){setEntry(d,'Float',`Crosshair${N}LinesLineLengthVertical`,after.crosshair[k].length);if(pr)pr.p.primary[k+'Lines'].lineLengthVertical=after.crosshair[k].length}
 if(after.crosshair.color!==before.crosshair.color){const c=rgba(after.crosshair.color),own=!XCOLORS[after.crosshair.color];setEntry(d,'Bool','CrosshairUseCustomColor',own);setEntry(d,'String',own?'CrosshairColorCustom':'CrosshairColor',toFlat(c));if(pr){pr.p.primary.bUseCustomColor=own;pr.p.primary[own?'colorCustom':'color']=c;xh=true}}
 if(xh)find(d,'String','SavedCrosshairProfileData').value=JSON.stringify(pr.all);
 for(const id in ACTION)if(after.keys[id]!==before.keys[id]){const [name,scale]=ACTION[id],m=mapping(d,id),key=after.keys[id];
  if(m){m.key=key;for(const f of ['alt','cmd','ctrl','shift'])if(f in m)m[f]=false}
  else if(isAxis(id))(d.axisMappings??=[]).push({bindIndex:0,characterName:'None',key,name,scale});
  else(d.actionMappings??=[]).push({alt:false,bindIndex:0,characterName:'None',cmd:false,ctrl:false,key,name,shift:false})}
 return d;
}
// nazwy klawiszy: zdarzenie przeglądarki -> nazwa u Riota -> napis w oknie
const NUM=['Zero','One','Two','Three','Four','Five','Six','Seven','Eight','Nine'];
const CODE={Space:'SpaceBar',ControlLeft:'LeftControl',ControlRight:'RightControl',ShiftLeft:'LeftShift',ShiftRight:'RightShift',AltLeft:'LeftAlt',AltRight:'RightAlt',ArrowUp:'Up',ArrowDown:'Down',ArrowLeft:'Left',ArrowRight:'Right',Backspace:'BackSpace',BracketLeft:'LeftBracket',BracketRight:'RightBracket',Quote:'Apostrophe',Minus:'Hyphen',Equal:'Equals',Backquote:'Tilde',NumpadAdd:'Add',NumpadSubtract:'Subtract',NumpadMultiply:'Multiply',NumpadDivide:'Divide',NumpadDecimal:'Decimal',NumpadEnter:'Enter'};
const PLAIN=['Tab','Enter','CapsLock','Insert','Delete','Home','End','PageUp','PageDown','Comma','Period','Slash','Semicolon','Backslash'];
const riotKey=c=>/^Key[A-Z]$/.test(c)?c[3]:/^Digit\d$/.test(c)?NUM[c[5]]:/^Numpad\d$/.test(c)?'NumPad'+NUM[c[6]]:/^F\d+$/.test(c)?c:CODE[c]||(PLAIN.includes(c)?c:null);
const MOUSE=['LeftMouseButton','MiddleMouseButton','RightMouseButton','ThumbMouseButton','ThumbMouseButton2'];
const LABEL={None:'Not set',SpaceBar:'Space',LeftControl:'Left Ctrl',RightControl:'Right Ctrl',LeftShift:'Left Shift',RightShift:'Right Shift',LeftAlt:'Left Alt',RightAlt:'Right Alt',BackSpace:'Backspace',CapsLock:'Caps Lock',PageUp:'Page Up',PageDown:'Page Down',Up:'Up arrow',Down:'Down arrow',Left:'Left arrow',Right:'Right arrow',LeftMouseButton:'Left mouse',RightMouseButton:'Right mouse',MiddleMouseButton:'Middle mouse',ThumbMouseButton:'Mouse 4',ThumbMouseButton2:'Mouse 5',MouseScrollUp:'Wheel up',MouseScrollDown:'Wheel down',Comma:',',Period:'.',Slash:'/',Semicolon:';',Backslash:'\\',LeftBracket:'[',RightBracket:']',Apostrophe:"'",Hyphen:'-',Equals:'=',Tilde:'`'};
const keyLabel=k=>LABEL[k]||(NUM.includes(k)?String(NUM.indexOf(k)):k.startsWith('NumPad')?'Num '+NUM.indexOf(k.slice(6)):k);
