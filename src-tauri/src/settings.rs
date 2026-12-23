//! Kopiowanie ustawień Valoranta z głównego konta na pozostałe.
//!
//! Riot trzyma ustawienia konta w jednym dokumencie i zapisuje w nim tylko to, co różni się od domyślnych.
//! Dlatego skopiowanie części oznacza podmianę: wpisy tej części znikają z konta, a wchodzą wpisy z głównego.
//! Rzeczy osobiste (zaakceptowane regulaminy, wyciszone słowa, urządzenia głosowe) zawsze zostają na swoim koncie.
//! Podział na części i lista rzeczy osobistych za projektem ValorantCM (MIT, © 2026 ItzRxg3).
use crate::{login, riot::{self, Local, Session}, store::now, App};
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, Manager};

pub const PARTS: [&str; 6] = ["mouse", "crosshair", "keys", "map", "sound", "other"];
const ARRAYS: [&str; 4] = ["floatSettings", "boolSettings", "intSettings", "stringSettings"];
const BINDS: [&str; 4] = ["actionMappings", "axisMappings", "settingsProfiles", "settingsProfileData"];
const VERSION: &str = "roamingSetttingsVersion"; // literówka jest po stronie Riota
const PERSONAL: [&str; 10] = ["DeletedInboxEntries", "PreferredGamePods", "VoiceDeviceRenderHandle", "VoiceDeviceCaptureHandle", "ContextAwareModuleComplete",
    "CollectionShowOwnedOnly", "ShootingRangeSkillTestSetting", "ShootingRangeBotArmorEnabled", "LocalSettingsVersion", "MutedWords"];
const PERSONAL_START: [&str; 4] = ["Has", "LastSeen", "LastAccepted", "LastKnown"];

/// odczyty i zapisy na serwerze Riota idą pojedynczo
static ONE: Mutex<()> = Mutex::new(());

fn name(e: &Value) -> &str { e["settingEnum"].as_str().and_then(|s| s.rsplit("::").next()).unwrap_or("") }

/// Do której części należy ustawienie. None: osobiste, nie ruszamy.
fn part_of(n: &str) -> Option<&'static str> {
    let has = |l: &[&str]| l.iter().any(|m| n.contains(m));
    if n.is_empty() || PERSONAL.contains(&n) || PERSONAL_START.iter().any(|p| n.starts_with(p)) { None }
    else if n.contains("Crosshair") { Some("crosshair") }
    else if n.ends_with("PushToTalkKey") { Some("keys") }
    else if n.starts_with("Mic") || has(&["Volume", "Music", "Voice", "Voip", "PushToTalk", "HRTF", "Audio", "Sound"]) { Some("sound") }
    else if has(&["Sensitivity", "Mouse", "RawInput"]) { Some("mouse") }
    else if has(&["Minimap", "Megamap"]) { Some("map") }
    else { Some("other") }
}

fn list<'a>(d: &'a Value, k: &str) -> &'a [Value] { d[k].as_array().map(Vec::as_slice).unwrap_or(&[]) }

/// Ustawienia konta `target` z podmienionymi częściami z konta głównego.
fn merge(main: &Value, target: &Value, on: &dyn Fn(&str) -> bool) -> Value {
    let mut out = target.as_object().cloned().unwrap_or_default();
    for arr in ARRAYS {
        let goes = |e: &&Value| part_of(name(e)).is_some_and(on);
        let all: Vec<Value> = list(target, arr).iter().filter(|e| !goes(e)).chain(list(main, arr).iter().filter(goes)).cloned().collect();
        if !all.is_empty() || out.contains_key(arr) { out.insert(arr.into(), all.into()); }
    }
    if on("keys") {
        for k in BINDS {
            match main.get(k) {
                Some(v) => { out.insert(k.into(), v.clone()); }
                // brak wpisu na głównym koncie to domyślne klawisze
                None if k.ends_with("Mappings") => { out.insert(k.into(), json!([])); }
                None => {}
            }
        }
    }
    // pełna kopia bierze też wersję zapisu, inaczej gra przerabiałaby go drugi raz
    if let Some(v) = main.get(VERSION) { if !out.contains_key(VERSION) || PARTS.iter().all(|p| on(p)) { out.insert(VERSION.into(), v.clone()); } }
    Value::Object(out)
}

fn entry_key(e: &Value) -> String {
    if let Some(s) = e["settingEnum"].as_str() { return s.into() }
    let side = e["scale"].as_f64().map(|s| s < 0.0);
    format!("{}|{}|{}|{side:?}", e["name"].as_str().unwrap_or(""), e["characterName"].as_str().unwrap_or("None"), e["bindIndex"].as_i64().unwrap_or(0))
}

/// Nakłada na aktualne ustawienia tylko to, co zmieniono w ALTSET od ostatniego odczytu.
fn apply_edits(base: &Value, edited: &Value, current: &Value) -> Value {
    let mut out = current.as_object().cloned().unwrap_or_default();
    for arr in ARRAYS.iter().chain(&BINDS[..2]) {
        let old: BTreeMap<String, &Value> = list(base, arr).iter().map(|e| (entry_key(e), e)).collect();
        let changed: Vec<&Value> = list(edited, arr).iter().filter(|e| old.get(&entry_key(e)).is_none_or(|o| !same(o, e))).collect();
        if changed.is_empty() { continue }
        let mut l = list(current, arr).to_vec();
        for c in changed {
            let k = entry_key(c);
            l.retain(|e| entry_key(e) != k);
            l.push(c.clone());
        }
        out.insert(arr.to_string(), l.into());
    }
    Value::Object(out)
}

/// Porównanie odporne na kolejność wpisów i zaokrąglenia liczb.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap_or(0.0) - y.as_f64().unwrap_or(0.0)).abs() < 1e-5,
        (Value::Array(x), Value::Array(y)) => {
            let sorted = |l: &[Value]| { let mut v: Vec<(String, Value)> = l.iter().map(|e| (if e.is_object() { entry_key(e) } else { String::new() }, e.clone())).collect(); v.sort_by(|p, q| p.0.cmp(&q.0)); v };
            x.len() == y.len() && sorted(x).iter().zip(&sorted(y)).all(|(p, q)| same(&p.1, &q.1))
        }
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

// pliki

fn folder(dir: &Path) -> PathBuf { dir.join("settings") }
fn own_path(dir: &Path, puuid: &str) -> Option<PathBuf> { riot::is_uuid(puuid).then(|| folder(dir).join(format!("own-{puuid}.json"))) }
fn load(p: &Path) -> Option<Value> { serde_json::from_slice(&fs::read(p).ok()?).ok() }
fn store(p: &Path, v: &Value) -> Result<(), String> {
    let tmp = p.with_extension("tmp");
    fs::create_dir_all(p.parent().unwrap_or(p)).and_then(|_| fs::write(&tmp, v.to_string())).and_then(|_| fs::rename(&tmp, p)).map_err(|e| format!("Could not save the settings on this PC: {e}"))
}
/// {puuid, base: jak odczytano, doc: z poprawkami z ALTSET}
fn main_file(dir: &Path, puuid: &str) -> Option<Value> { load(&folder(dir).join("main.json")).filter(|v| !puuid.is_empty() && v["puuid"] == puuid && v["doc"].is_object()) }
fn save_main(dir: &Path, puuid: &str, base: &Value, doc: &Value) -> Result<(), String> { store(&folder(dir).join("main.json"), &json!({ "puuid": puuid, "base": base, "doc": doc })) }
pub fn forget_main(dir: &Path) { let _ = fs::remove_file(folder(dir).join("main.json")); }
pub fn forget_own(dir: &Path, puuid: &str) { if let Some(p) = own_path(dir, puuid) { let _ = fs::remove_file(p); } }

// serwer Riota

/// Zapisuje ustawienia konta i sprawdza, czy Riot je przyjął. Wcześniej odkłada na bok własne ustawienia tego konta.
fn write(dir: &Path, s: &Session, region: &str, current: &Value, new: &Value, keep_own: bool) -> Result<bool, String> {
    if same(current, new) { return Ok(false) }
    if keep_own {
        let p = own_path(dir, &s.puuid).ok_or("This account has no Riot identifier yet.")?;
        if !p.exists() { store(&p, current)? }
    }
    riot::prefs_put(s, region, new)?;
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(700));
        if riot::prefs_get(s, region)?.is_some_and(|v| same(&v, new)) { return Ok(true) }
    }
    Err("Riot did not keep the new settings. Try again in a moment.".into())
}

fn session(puuid: &str) -> Result<Session, String> {
    let s = Local::connect().and_then(|l| l.session()).ok_or("nobody")?;
    if s.puuid == puuid { Ok(s) } else { Err("other".into()) }
}

struct Main { id: String, name: String, puuid: String, region: String, dir: PathBuf }
fn main_account(h: &AppHandle) -> Option<Main> {
    let app = h.state::<App>(); let s = app.s();
    let a = s.get(&s.data.main).ok()?;
    Some(Main { id: a.id.clone(), name: a.name.clone(), puuid: a.puuid.clone(), region: a.region.clone(), dir: s.dir.clone() })
}

/// Główne konto jest zalogowane: wyślij poprawki z ALTSET albo pobierz to, co jest w grze. Prawda: coś się zmieniło.
fn sync_main(h: &AppHandle, m: &Main, s: &Session) -> Result<bool, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let file = main_file(&m.dir, &m.puuid);
    let push = h.state::<App>().s().data.copy.push_main;
    let current = riot::prefs_get(s, &m.region)?.ok_or_else(|| format!("{} has no VALORANT settings yet. Start the game on it once.", m.name))?;
    if let (true, Some(f)) = (push, &file) {
        if login::valorant_running() { return Ok(false) } // gra nadpisałaby poprawki przy zamykaniu
        let new = apply_edits(&f["base"], &f["doc"], &current);
        write(&m.dir, s, &m.region, &current, &new, true)?;
        save_main(&m.dir, &m.puuid, &new, &new)?;
        done(h, |c| c.push_main = false)?;
        return Ok(true);
    }
    let changed = !file.is_some_and(|f| same(&f["doc"], &current));
    if changed { save_main(&m.dir, &m.puuid, &current, &current)?; }
    done(h, |c| c.read_at = now())?;
    Ok(changed)
}

fn done(h: &AppHandle, f: impl FnOnce(&mut crate::store::Copy)) -> Result<(), String> {
    let app = h.state::<App>(); let mut s = app.s();
    f(&mut s.data.copy);
    s.save()
}

/// Wołane w tle, gdy ktoś jest zalogowany. Cicho pomija konta inne niż główne.
pub fn follow(h: &AppHandle) {
    let Some(m) = main_account(h) else { return };
    let Ok(s) = session(&m.puuid) else { return };
    if sync_main(h, &m, &s).unwrap_or(false) { let _ = h.emit("settings", ()); }
}

/// Po zalogowaniu, zanim ruszy gra. Zwraca dopisek do komunikatu.
pub fn after_sign_in(h: &AppHandle, id: &str, say: &dyn Fn(&str)) -> Result<Option<String>, String> {
    let app = h.state::<App>();
    let (acc, copy, dir) = { let s = app.s(); (s.get(id)?.clone(), s.data.copy.clone(), s.dir.clone()) };
    // sesja bywa gotowa chwilę po logowaniu
    let mut s = session(&acc.puuid);
    for _ in 0..10 { if s.is_ok() { break } std::thread::sleep(Duration::from_millis(800)); s = session(&acc.puuid); }
    let s = s.map_err(|_| "the Riot Client did not open a session for this account")?;
    let m = main_account(h);

    if copy.restore.iter().any(|x| x == id) {
        say("Putting back this account’s own settings");
        restore(h, &dir, &s, &acc.region, id)?;
        return Ok(Some("with its own settings back".into()));
    }
    let Some(m) = m else { return Ok(None) };
    if m.id == id {
        say(if copy.push_main { "Saving your settings changes" } else { "Reading game settings" });
        if sync_main(h, &m, &s)? { let _ = h.emit("settings", ()); }
        return Ok(None);
    }
    if !copy.confirmed || copy.off.iter().any(|x| x == id) { return Ok(None) }
    let Some(f) = main_file(&dir, &m.puuid) else { return Ok(None) };
    say(&format!("Copying game settings from {}", m.name));
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let current = riot::prefs_get(&s, &acc.region)?.unwrap_or_else(|| json!({}));
    let new = merge(&f["doc"], &current, &|p| copy.parts.get(p).copied().unwrap_or(true));
    write(&dir, &s, &acc.region, &current, &new, true)?;
    Ok(Some(format!("with settings from {}", m.name)))
}

fn restore(h: &AppHandle, dir: &Path, s: &Session, region: &str, id: &str) -> Result<(), String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let p = own_path(dir, &s.puuid).ok_or("There are no saved settings for this account.")?;
    let own = load(&p).ok_or("There are no saved settings for this account.")?;
    let current = riot::prefs_get(s, region)?.unwrap_or_else(|| json!({}));
    write(dir, s, region, &current, &own, false)?;
    let _ = fs::remove_file(p);
    done(h, |c| c.restore.retain(|x| x != id))
}

// polecenia z okna

/// Wszystko, czego potrzebuje zakładka „Game settings”.
pub fn view(s: &crate::store::Store) -> Value {
    let c = &s.data.copy;
    let puuid = s.get(&s.data.main).map(|a| a.puuid.clone()).unwrap_or_default();
    let own: Vec<&str> = s.data.accounts.iter().filter(|a| own_path(&s.dir, &a.puuid).is_some_and(|p| p.exists())).map(|a| a.id.as_str()).collect();
    json!({ "doc": main_file(&s.dir, &puuid).map(|f| f["doc"].clone()), "confirmed": c.confirmed, "waiting": c.push_main, "read_at": c.read_at, "parts": c.parts, "off": c.off, "restore": c.restore, "own": own })
}

pub fn set_main(h: &AppHandle, id: &str) -> Result<(), String> {
    {
        let app = h.state::<App>(); let mut s = app.s();
        s.get(id)?;
        if s.data.main == id { return Ok(()) }
        s.data.main = id.into();
        let c = &mut s.data.copy;
        (c.confirmed, c.push_main, c.read_at) = (false, false, 0);
        c.off.retain(|x| x != id); c.restore.retain(|x| x != id);
        forget_main(&s.dir);
        s.save()?;
    }
    follow(h); // jeśli jest właśnie zalogowane, odczytaj od razu
    Ok(())
}

pub fn read_now(h: &AppHandle) -> Result<(), String> {
    let m = main_account(h).ok_or("Pick a main account first.")?;
    let s = session(&m.puuid).map_err(|_| format!("Sign in to {} first, then read its settings.", m.name))?;
    sync_main(h, &m, &s).map(|_| ())
}

pub fn save(h: &AppHandle, doc: Option<Value>, parts: Map<String, Value>, off: Vec<String>, confirm: bool) -> Result<String, String> {
    let m = main_account(h).ok_or("Pick a main account first.")?;
    let mut push = false;
    if let Some(d) = doc.filter(|d| d.is_object()) {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let f = main_file(&m.dir, &m.puuid).ok_or("The settings of this account are not loaded yet.")?;
        if !same(&f["doc"], &d) { save_main(&m.dir, &m.puuid, &f["base"], &d)?; push = true }
    }
    done(h, |c| {
        c.parts = parts.iter().filter(|(k, _)| PARTS.contains(&k.as_str())).filter_map(|(k, v)| Some((k.clone(), v.as_bool()?))).collect();
        c.off = off; c.push_main |= push; c.confirmed |= confirm;
    })?;
    if confirm { return Ok("Settings confirmed. They copy when you sign in to your other accounts".into()) }
    if !push { return Ok("Changes saved".into()) }
    let later = format!("Saved. {} gets the change the next time you sign in with the game closed", m.name);
    Ok(match session(&m.puuid) {
        Ok(s) if !login::valorant_running() => { sync_main(h, &m, &s).map_err(|e| format!("Saved in ALTSET, but not on {} yet. {e}", m.name))?; format!("Saved on {}", m.name) }
        _ => later,
    })
}

pub fn put_back(h: &AppHandle, id: &str) -> Result<String, String> {
    let app = h.state::<App>();
    let (a, dir) = { let s = app.s(); (s.get(id)?.clone(), s.dir.clone()) };
    if !own_path(&dir, &a.puuid).is_some_and(|p| p.exists()) { return Err("There are no saved settings for this account.".into()) }
    done(h, |c| { for l in [&mut c.off, &mut c.restore] { if !l.iter().any(|x| x == id) { l.push(id.into()) } } })?;
    if let (Ok(s), false) = (session(&a.puuid), login::valorant_running()) { restore(h, &dir, &s, &a.region, id)?; return Ok(format!("{} has its own settings back", a.name)) }
    Ok(format!("{} gets its own settings back the next time you sign in to it", a.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn f(n: &str, v: f64) -> Value { json!({"settingEnum": format!("EAresFloatSettingName::{n}"), "value": v}) }
    fn b(n: &str, v: bool) -> Value { json!({"settingEnum": format!("EAresBoolSettingName::{n}"), "value": v}) }
    fn t(n: &str, v: &str) -> Value { json!({"settingEnum": format!("EAresStringSettingName::{n}"), "value": v}) }
    fn key(n: &str, k: &str) -> Value { json!({"name": n, "key": k, "bindIndex": 0, "characterName": "None", "alt": false, "cmd": false, "ctrl": false, "shift": false}) }

    fn main_doc() -> Value { json!({"roamingSetttingsVersion": 3, "floatSettings": [f("MouseSensitivity", 0.312), f("MinimapSize", 1.0)], "boolSettings": [b("HasAcceptedCodeOfConduct", true), b("ShowBlood", false)],
        "stringSettings": [t("SavedCrosshairProfileData", "{\"profiles\":[]}"), t("MutedWords", "main"), t("CrosshairColor", "(R=0,G=255,B=255,A=255)")], "intSettings": [], "actionMappings": [key("Jump", "MouseScrollDown")], "axisMappings": []}) }
    fn smurf() -> Value { json!({"roamingSetttingsVersion": 2, "floatSettings": [f("MouseSensitivity", 1.5), f("MouseSensitivityADS", 0.5), f("OverallVolume", 0.2)], "boolSettings": [b("HasSeenIntro", true)],
        "stringSettings": [t("MutedWords", "smurf")], "actionMappings": [key("Crouch", "C")], "axisMappings": []}) }
    fn get<'a>(d: &'a Value, arr: &str, n: &str) -> Option<&'a Value> { list(d, arr).iter().find(|e| name(e) == n).map(|e| &e["value"]) }

    #[test]
    fn full_copy_keeps_personal_things() {
        let r = merge(&main_doc(), &smurf(), &|_| true);
        assert_eq!(get(&r, "floatSettings", "MouseSensitivity"), Some(&json!(0.312)));
        assert_eq!(get(&r, "floatSettings", "MouseSensitivityADS"), None, "main ma domyślne, więc smurf też");
        assert_eq!(get(&r, "floatSettings", "OverallVolume"), None);
        assert_eq!(get(&r, "stringSettings", "MutedWords"), Some(&json!("smurf")));
        assert_eq!(get(&r, "boolSettings", "HasSeenIntro"), Some(&json!(true)));
        assert_eq!(get(&r, "boolSettings", "HasAcceptedCodeOfConduct"), None);
        assert_eq!(r["actionMappings"], json!([key("Jump", "MouseScrollDown")]));
        assert_eq!(r[VERSION], 3);
        assert!(same(&merge(&main_doc(), &r, &|_| true), &r), "druga kopia nic nie zmienia");
    }
    #[test]
    fn only_chosen_parts() {
        let r = merge(&main_doc(), &smurf(), &|p| p == "crosshair");
        assert_eq!(get(&r, "floatSettings", "MouseSensitivity"), Some(&json!(1.5)));
        assert_eq!(get(&r, "stringSettings", "CrosshairColor"), Some(&json!("(R=0,G=255,B=255,A=255)")));
        assert_eq!(r["actionMappings"], json!([key("Crouch", "C")]));
        assert_eq!(r[VERSION], 2);
    }
    #[test]
    fn account_without_settings() {
        let r = merge(&main_doc(), &json!({}), &|_| true);
        assert_eq!(get(&r, "floatSettings", "MouseSensitivity"), Some(&json!(0.312)));
        assert_eq!(r[VERSION], 3);
    }
    #[test]
    fn edits_do_not_undo_changes_made_in_game() {
        let base = main_doc();
        let mut edited = base.clone();
        edited["floatSettings"][0]["value"] = json!(0.25);
        edited["actionMappings"].as_array_mut().unwrap().push(key("Crouch", "LeftAlt"));
        let mut current = base.clone();
        current["floatSettings"][1]["value"] = json!(1.2);
        let r = apply_edits(&base, &edited, &current);
        assert_eq!(get(&r, "floatSettings", "MouseSensitivity"), Some(&json!(0.25)));
        assert_eq!(get(&r, "floatSettings", "MinimapSize"), Some(&json!(1.2)));
        assert_eq!(r["actionMappings"].as_array().unwrap().len(), 2);
    }
    #[test]
    fn comparing() {
        let mut other = main_doc();
        other["stringSettings"].as_array_mut().unwrap().reverse();
        other["floatSettings"][0]["value"] = json!(0.3120000005);
        assert!(same(&main_doc(), &other));
        other["floatSettings"][0]["value"] = json!(0.313);
        assert!(!same(&main_doc(), &other));
    }
}
