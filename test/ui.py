from playwright.sync_api import sync_playwright
import os
U='file:///home/claude/altset/ui/index.html'; O='/tmp/ui/'; os.makedirs(O,exist_ok=True); errs=[]
with sync_playwright() as p:
    b=p.chromium.launch(executable_path='/usr/bin/google-chrome',args=['--no-sandbox','--allow-file-access-from-files'])
    def new(pre='',w=1120,h=760):
        g=b.new_page(viewport={'width':w,'height':h}); g.on('pageerror',lambda e:errs.append(str(e))); g.on('console',lambda m:m.type=='error' and errs.append(m.text)); g.add_init_script(pre+open('/home/claude/altset/test/mock.js').read()); g.goto(U); g.wait_for_timeout(500)
        g.add_style_tag(content='html{background:#04191d}'); return g
    s=lambda n:(g.wait_for_timeout(350),g.screenshot(path=O+n+'.png'))
    g=new(); s('1-konta')
    g.click('[data-row="2"]'); assert 'DISSENTER' in g.inner_text('.who')
    g.click('.hero [data-do=login]'); g.wait_for_timeout(150); s('2-logowanie'); g.click('[data-do=cancel]'); g.wait_for_timeout(100)
    g.click('.head [data-do=add]'); g.click('dialog .go'); assert 'Enter the Riot ID' in g.inner_text('dialog .err')
    g.fill('dialog [name=name]','ZIOMEK#EUNE'); assert g.input_value('dialog [name=tag]')=='EUNE' and g.input_value('dialog [name=name]')=='ZIOMEK'
    g.fill('dialog [name=login]','x'); g.fill('dialog [name=password]','tajne'); s('3-dodaj'); g.click('dialog .go'); g.wait_for_timeout(200); assert g.locator('.row').count()==6 and g.inner_text('.who').startswith('ZIOMEK')
    g.click('.hero [data-do=edit]'); g.wait_for_timeout(100); assert g.input_value('dialog [name=password]')=='' and g.input_value('dialog [name=login]')=='moj_login'
    g.click('dialog [data-do=del]'); g.wait_for_timeout(200); s('4-usun'); g.click('dialog .bad'); g.wait_for_timeout(200); assert g.locator('.row').count()==5
    g.evaluate('window.__game=1'); g.click('.row [data-do=login]'); g.wait_for_timeout(150); assert 'A game is' in g.inner_text('dialog'); g.keyboard.press('Escape'); g.wait_for_timeout(150); assert g.evaluate('App.login')is None
    V=lambda n:g.evaluate("n=>['floatSettings','boolSettings','intSettings','stringSettings'].flatMap(k=>__st.settings.doc[k]).find(e=>e.settingEnum.endsWith('::'+n))?.value",n)
    g.click('nav [data-page=game]'); s('5-gra-pusta'); g.evaluate('__fail=1'); g.click('[data-do=gs-read]'); g.wait_for_timeout(120); assert 'Sign in to' in g.inner_text('#toast') and g.is_enabled('[data-do=gs-read]'); g.evaluate('__fail=0'); g.click('[data-do=gs-read]'); g.wait_for_timeout(150)
    N=lambda k:g.input_value(f'[type=number][data-v="{k}"]')
    assert N('mouse.sens')=='0.312' and N('mouse.ads')=='1' and not g.locator('#gsave').is_visible(); s('6-mysz')
    # samo obejrzenie wszystkich zakładek niczego nie zmienia
    for t in ['crosshair','keys','map','sound','copy']: g.click(f'[data-tab={t}]')
    assert not g.evaluate('Game.dirty()') and g.evaluate("JSON.stringify(writeDoc(Game.info.doc,Game.saved.values,Game.cur.values))===JSON.stringify(Game.info.doc)")
    g.click('[data-do=gs-confirm]'); g.wait_for_timeout(120); assert g.evaluate('__st.settings.confirmed') and g.locator('[data-do=gs-confirm]').count()==0 and g.evaluate("JSON.stringify(__st.settings.doc)===JSON.stringify(__doc)")
    g.click('[data-tab=mouse]'); g.fill('[type=number][data-v="mouse.sens"]','0.4')
    g.click('[data-tab=crosshair]'); assert N('crosshair.inner.length')=='4' and g.get_attribute('[data-color="#00ffff"]','aria-pressed')=='true'
    g.fill('[type=number][data-v="crosshair.inner.length"]','7'); g.fill('[data-custom]','#12ab34'); s('7-celownik')
    g.click('[data-tab=keys]'); K=lambda k:g.inner_text(f'[data-key={k}]'); assert K('jump')=='Wheel down' and K('forward')=='W' and K('primary')=='1' and K('radio')=='.'
    g.click('[data-key=forward]'); g.keyboard.press('ArrowUp'); g.click('[data-key=crouch]'); g.keyboard.press('Alt'); g.click('[data-key=jump]'); g.keyboard.press('Space'); g.wait_for_timeout(60); assert K('jump')=='Space' and K('crouch')=='Left Alt' and K('forward')=='Up arrow',(K('jump'),K('crouch'))
    g.click('[data-key=ping]'); g.click('[data-key=ping]',button='middle'); assert K('ping')=='Middle mouse'
    g.click('[data-key=fire]'); g.click('[data-key=fire]'); assert K('fire')=='Left mouse' and g.locator('.rec').count()==0
    g.click('[data-key=c]'); g.keyboard.press('q'); g.wait_for_timeout(50); assert g.locator('.key.dup').count()==2; s('8-klawisze')
    g.click('[data-tab=map]'); g.select_option('[data-v="map.rotate"]','false'); g.select_option('[data-v="map.names"]','1'); s('9-mapa')
    g.click('[data-tab=sound]'); assert N('sound.master')=='35'; g.fill('[type=number][data-v="sound.master"]','50'); g.fill('[type=number][data-v="sound.chat"]','80'); s('9b-dzwiek')
    g.click('[data-tab=copy]'); assert g.is_checked('[data-target="2"]'); g.uncheck('[data-target="2"]'); g.uncheck('[data-part=sound]'); s('10-kopiowanie')
    g.click('[data-do=gs-save]'); g.wait_for_timeout(150); assert not g.evaluate('Game.dirty()')
    assert V('MouseSensitivity')==.4 and V('CrosshairInnerLinesLineLength')==7 and V('CrosshairInnerLinesLineLengthVertical')==7 and V('CrosshairUseCustomColor') is True and V('CrosshairColorCustom')=='(R=18,G=171,B=52,A=255)' and V('MinimapRotates') is False and V('MegamapCalloutVisibility')==1 and V('OverallVolume')==.5 and V('VoiceVolume')==80 and V('HasSeenIntro') is True and V('MouseSensitivityADS') is None
    p=g.evaluate("JSON.parse(['stringSettings'].flatMap(k=>__st.settings.doc[k]).find(e=>e.settingEnum.endsWith('ProfileData')).value).profiles[1].primary"); assert p['innerLines']['lineLength']==7 and p['bUseCustomColor'] and p['colorCustom']['g']==171,p
    d=g.evaluate('__st.settings.doc'); am={m['name']:m['key'] for m in d['actionMappings']}; assert am=={'Jump':'SpaceBar','Crouch':'LeftAlt','Ping':'MiddleMouseButton','Activate_GrenadeAbility':'Q'},am
    assert d['axisMappings']==[{'bindIndex':0,'characterName':'None','key':'Up','name':'MoveForward','scale':1}]
    assert g.evaluate("__st.settings.off.join()")=='2' and g.evaluate("__st.settings.parts.sound") is False
    g.click('[data-do=gs-restore]'); g.wait_for_timeout(100); assert 'at the next sign-in' in g.inner_text('.own') and not g.is_checked('[data-target="3"]'); s('10b-po')
    # zmiana głównego konta
    g.click('nav [data-page=accounts]'); assert 'Main account' in g.inner_text('.hero'); g.click('[data-row="3"]'); g.click('.hero [data-do=main]'); g.wait_for_timeout(150); s('10c-main'); g.evaluate("__signed='3'"); g.click('dialog .go'); g.wait_for_timeout(200)
    assert g.evaluate('__st.main')=='3' and 'Main account' in g.inner_text('.hero') and g.locator('.star').count()==1; g.click('nav [data-page=game]'); assert g.locator('[data-do=gs-confirm]').is_visible(); s('10d-nowy')
    # zmiana z gry w tle nie kasuje niezapisanych poprawek
    g.click('[data-tab=mouse]'); g.evaluate("__st.settings.doc.floatSettings[0].value=.9;__settings()"); g.wait_for_timeout(80); assert N('mouse.sens')=='0.9'
    g.fill('[type=number][data-v="mouse.sens"]','0.7'); g.evaluate("__st.settings.doc.floatSettings[0].value=.8;__settings()"); g.wait_for_timeout(80); assert N('mouse.sens')=='0.7'; g.click('[data-do=gs-undo]')
    g.click('nav [data-page=app]'); s('11-program')
    g.click('nav [data-page=accounts]'); g.focus('[data-row="3"]'); g.evaluate('__st.accounts[1].rank.rr=99;__fire()'); g.wait_for_timeout(150); assert '99 RR' in g.inner_text('[data-row="2"]') and g.evaluate('document.activeElement.dataset.row')=='3'
    g=new('window.__empty=1;'); s('12-pusto'); g=new('',940,620); s('13-male'); g.click('nav [data-page=game]'); g.click('[data-do=gs-read]'); g.click('[data-tab=crosshair]'); s('14-male-cel'); g=new('window.__nomain=1;'); g.click('nav [data-page=game]'); s('17-wybor')
    g=new(); assert not g.locator('#upd').is_visible(); g.evaluate("__update('0.4.0')"); g.wait_for_timeout(500); assert '0.4.0' in g.inner_text('#upd'); s('15-update')
    g.evaluate('__busy=1'); g.click('[data-do=update]'); g.wait_for_timeout(100); assert g.is_enabled('[data-do=update]') and 'Finish' in g.inner_text('#toast')
    g.evaluate('__busy=0'); g.click('nav [data-page=game]'); g.click('[data-do=gs-read]'); g.fill('[type=number][data-v="mouse.sens"]','2'); g.click('[data-do=update]'); g.wait_for_timeout(100); assert 'Unsaved' in g.inner_text('dialog') and not g.evaluate('window.__installed'); g.click('dialog .go'); g.wait_for_timeout(200); assert g.evaluate('__installed')==1
    g=new("window.__upd='0.4.0';",940,620); assert g.locator('#upd').is_visible(); s('16-update-male')
    b.close()
print('bledy:',errs)
