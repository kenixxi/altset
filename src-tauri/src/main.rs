#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod login;
mod riot;
mod secret;
mod settings;
mod store;
mod update;

use serde_json::{json, Value};
use std::{sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex, MutexGuard}, time::{Duration, Instant}};
use store::{now, Account, Store, MAX_ACCOUNTS};
use tauri::{AppHandle, Emitter, Manager, State};

struct App { store: Mutex<Store>, busy: AtomicBool, stop: Arc<AtomicBool> }
impl App { fn s(&self) -> MutexGuard<'_, Store> { self.store.lock().unwrap_or_else(|e| e.into_inner()) } }
type R<T> = Result<T, String>;

/// To, co widzi okno. Bez loginów i haseł.
#[tauri::command]
fn state(app: State<App>) -> Value {
    let s = app.s(); let d = &s.data;
    json!({
        "version": env!("CARGO_PKG_VERSION"), "max": MAX_ACCOUNTS, "main": d.main, "settings": settings::view(&s),
        "options": { "launch_game": d.options.launch_game, "riot_path": d.options.riot_path, "found_path": login::find_client("") },
        "accounts": d.accounts.iter().map(|a| json!({ "id": a.id, "name": a.name, "tag": a.tag, "region": a.region, "note": a.note, "level": a.level, "card": a.card, "rank": a.rank, "last_login": a.last_login })).collect::<Vec<_>>()
    })
}

#[tauri::command]
fn account_login(app: State<App>, id: String) -> R<String> { Ok(app.s().get(&id)?.login.clone()) }

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn save_account(app: State<App>, id: Option<String>, name: String, tag: String, login: String, password: Option<String>, note: String, region: String) -> R<String> {
    let (name, tag, login) = (name.trim().to_string(), tag.trim().trim_start_matches('#').to_string(), login.trim().to_string());
    if name.is_empty() || tag.is_empty() || login.is_empty() { return Err("Enter the Riot ID, tag and username.".into()) }
    if !riot::REGIONS.contains(&region.as_str()) { return Err("Pick a region.".into()) }
    let secret = password.map(zeroize::Zeroizing::new).map(|p| secret::seal(&p)).transpose()?;
    let mut s = app.s();
    if s.data.accounts.iter().any(|a| Some(&a.id) != id.as_ref() && a.login.eq_ignore_ascii_case(&login)) { return Err("An account with this username is already here.".into()) }
    let id = match id {
        Some(id) => {
            let a = s.get_mut(&id)?;
            // inny gracz pod tym wpisem: stare dane już go nie dotyczą
            let other = !a.login.eq_ignore_ascii_case(&login);
            if !a.name.eq_ignore_ascii_case(&name) || !a.tag.eq_ignore_ascii_case(&tag) || !a.login.eq_ignore_ascii_case(&login) { a.puuid.clear(); a.rank = None; a.level = None; a.card.clear() }
            (a.name, a.tag, a.login, a.note, a.region) = (name, tag, login, note.trim().into(), region);
            if let Some(x) = secret { a.secret = x }
            // pod głównym kontem jest teraz ktoś inny: jego ustawienia trzeba zatwierdzić od nowa
            if other && s.data.main == id { s.data.copy.confirmed = false; s.data.copy.push_main = false; settings::forget_main(&s.dir) }
            id
        }
        None => {
            if s.data.accounts.len() >= MAX_ACCOUNTS { return Err(format!("You can have up to {MAX_ACCOUNTS} accounts.")) }
            let secret = secret.ok_or("Enter the password.")?;
            let id = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
            s.data.accounts.push(Account { id: id.clone(), login, secret, name, tag, region, note: note.trim().into(), ..Default::default() });
            id
        }
    };
    s.save()?;
    Ok(id)
}

#[tauri::command]
fn delete_account(app: State<App>, id: String) -> R<()> {
    let mut s = app.s();
    if let Ok(p) = s.get(&id).map(|a| a.puuid.clone()) { settings::forget_own(&s.dir, &p) }
    s.data.accounts.retain(|a| a.id != id);
    let c = &mut s.data.copy;
    c.off.retain(|x| *x != id); c.restore.retain(|x| *x != id);
    if s.data.main == id { s.data.main.clear(); s.data.copy.confirmed = false; s.data.copy.push_main = false; settings::forget_main(&s.dir) }
    s.save()
}

#[tauri::command]
fn save_options(app: State<App>, patch: Value) -> R<()> {
    let mut s = app.s();
    if let Some(v) = patch["launch_game"].as_bool() { s.data.options.launch_game = v }
    if let Some(v) = patch["riot_path"].as_str() {
        if !v.is_empty() && login::find_client(v).is_none() { return Err("There is no RiotClientServices.exe at that location.".into()) }
        s.data.options.riot_path = v.into();
    }
    s.save()
}

async fn aside<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> { tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())? }

#[tauri::command]
async fn set_main(h: AppHandle, id: String) -> R<()> { aside(move || settings::set_main(&h, &id)).await }
#[tauri::command]
async fn read_settings(h: AppHandle) -> R<()> { aside(move || settings::read_now(&h)).await }
#[tauri::command]
async fn save_settings(h: AppHandle, doc: Option<Value>, parts: serde_json::Map<String, Value>, off: Vec<String>, confirm: bool) -> R<String> { aside(move || settings::save(&h, doc, parts, off, confirm)).await }
#[tauri::command]
async fn restore_settings(h: AppHandle, id: String) -> R<String> { aside(move || settings::put_back(&h, &id)).await }

/// Zwraca pusty tekst albo to, co nie wyszło.
#[tauri::command]
async fn refresh_ranks(h: AppHandle) -> R<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (fail, skipped) = update_ranks(&h, true)?;
        Ok(match (fail, skipped) { (Some(e), _) => e, (_, true) => "Accounts you haven’t signed in to yet have no rank to show.".into(), _ => String::new() })
    }).await.map_err(|e| e.to_string())?
}

/// Czyta rangi na sesji konta zalogowanego teraz w kliencie Riota: zawsze jego własną,
/// a przy `all` także innych kont, na które już kiedyś się logowano.
fn update_ranks(h: &AppHandle, all: bool) -> R<(Option<String>, bool)> {
    let none = "Ranks refresh while you are signed in to the Riot Client. Sign in to any account first.";
    let l = riot::Local::connect().ok_or(none)?;
    let session = l.session().ok_or(none)?;
    let (me, login, alias) = (session.puuid.clone(), l.username(), l.alias());
    let app = h.state::<App>();
    {
        // konto zalogowane ręcznie w kliencie też rozpoznaj, po loginie
        let mut s = app.s();
        if let Some(a) = s.data.accounts.iter_mut().find(|a| a.puuid == me || login.as_ref().is_some_and(|u| u.eq_ignore_ascii_case(&a.login))) {
            a.puuid = me.clone();
            if let Some((n, t)) = alias { (a.name, a.tag) = (n, t) }
        }
    }
    let accounts = app.s().data.accounts.clone();
    let mut d = riot::Direct::new(session)?;
    let (mut fail, mut skipped) = (None, false);
    for a in accounts {
        if a.puuid.is_empty() { skipped = true; continue }
        if a.puuid != me && !all { continue }
        let rank = d.rank(&a.puuid, &a.region);
        let (level, card) = if a.puuid == me { d.profile(&a.region) } else { (None, None) };
        let mut s = app.s();
        // konto mogło w międzyczasie zniknąć albo dostać nowe dane
        let Ok(x) = s.get_mut(&a.id) else { continue };
        if x.puuid != a.puuid { continue }
        match rank { Ok(r) => x.rank = Some(r), Err(e) => fail = Some(format!("{}: {e}", a.name)) }
        if level.is_some() { x.level = level }
        if let Some(c) = card { x.card = c }
    }
    app.s().save()?;
    Ok((fail, skipped))
}

/// Pilnuje rang w tle: co 3 minuty zalogowane konto, co 15 minut wszystkie, i zaraz po wyjściu z gry.
fn watch(h: AppHandle) {
    let ago = |s: u64| Instant::now().checked_sub(Duration::from_secs(s));
    let (mut playing, mut own, mut every) = (false, ago(3600), ago(3600));
    let mut after_game: Vec<Instant> = vec![];
    let mut hold = Instant::now();
    loop {
        std::thread::sleep(Duration::from_secs(5));
        if h.state::<App>().busy.load(Ordering::Relaxed) { continue }
        let now_playing = login::valorant_running();
        // Riot dolicza RR chwilę po meczu, więc sprawdź od razu i jeszcze raz po minucie
        if playing && !now_playing { after_game = vec![Instant::now(), Instant::now() + Duration::from_secs(60)] }
        playing = now_playing;
        let due = |t: Option<Instant>, s: u64| t.is_none_or(|t| t.elapsed() > Duration::from_secs(s));
        let ended = after_game.first().is_some_and(|t| *t <= Instant::now());
        let all = due(every, 900);
        if !ended && (Instant::now() < hold || !(all || due(own, 180))) { continue }
        if ended { after_game.remove(0); }
        if update_ranks(&h, all).is_ok() {
            own = Some(Instant::now());
            if all { every = own }
            let _ = h.emit("ranks", ());
            settings::follow(&h);
        } else {
            // nikt nie jest zalogowany albo nie ma internetu: nie dobijaj się co 5 sekund
            hold = Instant::now() + Duration::from_secs(20);
        }
    }
}

#[tauri::command]
fn cancel_login(app: State<App>) { app.stop.store(true, Ordering::Relaxed) }

#[tauri::command]
async fn login(h: AppHandle, id: String, force: bool) -> R<()> {
    let app = h.state::<App>();
    let (acc, opt) = { let s = app.s(); (s.get(&id)?.clone(), s.data.options.clone()) };
    let exe = login::find_client(&opt.riot_path).ok_or("Could not find the Riot Client. Set its location in the App tab.")?;
    let pass = secret::open(&acc.secret)?;
    if login::game_running() && !force { return Err("GAME_RUNNING".into()) }
    if app.busy.swap(true, Ordering::SeqCst) { return Err("A sign-in is already running.".into()) }
    app.stop.store(false, Ordering::Relaxed);
    let stop = app.stop.clone();
    let h2 = h.clone();
    std::thread::spawn(move || {
        let say = |t: &str| { let _ = h2.emit("login", json!({ "id": acc.id, "kind": "stage", "text": t })); };
        let res = (|| -> R<String> {
            // zanim poprzednie konto zniknie, zapisz jego ostatnią rangę
            say("Saving the current rank");
            let _ = update_ranks(&h2, false);
            login::check(&stop)?;
            if force { say("Closing the game"); login::close_game() }
            login::sign_in(&exe, &acc.login, &pass, &stop, &say)?;
            say("Signed in, checking the rank");
            after(&h2, &acc);
            // ustawienia nie mogą zablokować gry: jak się nie udadzą, powiedz to na końcu
            let (with, problem) = match settings::after_sign_in(&h2, &acc.id, &say) {
                Ok(w) => (w.map(|w| format!(" {w}")).unwrap_or_default(), String::new()),
                Err(e) => (String::new(), format!(". Game settings were not changed: {e}")),
            };
            login::check(&stop)?;
            if !opt.launch_game { return Ok(format!("Signed in to {}{with}{problem}", acc.name)) }
            launch(&stop, &say)?;
            Ok(format!("VALORANT is starting on {}{with}{problem}", acc.name))
        })();
        h2.state::<App>().busy.store(false, Ordering::SeqCst);
        let _ = h2.emit("login", json!({ "id": acc.id, "kind": "end", "ok": res.is_ok(), "text": res.unwrap_or_else(|e| e) }));
    });
    Ok(())
}

/// Po zalogowaniu zapamiętaj, kto to jest, i weź rangę prosto od Riota.
fn after(h: &AppHandle, acc: &Account) {
    let puuid = riot::Local::connect().and_then(|l| l.session()).map(|s| s.puuid);
    let app = h.state::<App>();
    {
        let mut s = app.s();
        if s.data.main.is_empty() { s.data.main = acc.id.clone() }
        if let Ok(a) = s.get_mut(&acc.id) { if let Some(p) = puuid { a.puuid = p } a.last_login = now(); }
        let _ = s.save();
    }
    let _ = update_ranks(h, true);
}

fn launch(stop: &AtomicBool, say: &dyn Fn(&str)) -> R<()> {
    say("Starting VALORANT");
    let mut t = Instant::now();
    let mut patching = false;
    while t.elapsed() < Duration::from_secs(60) {
        login::check(stop)?;
        if let Some(l) = riot::Local::connect() {
            match l.launchable() {
                Some(false) => {
                    // aktualizacja może trwać długo, wtedy nie liczymy limitu
                    if !patching { patching = true; say("VALORANT is updating. It will start when that’s done") }
                    if l.signed_in() { t = Instant::now() }
                }
                _ => if l.launch() { return Ok(()) }
            }
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
    Err("Signed in, but VALORANT did not start. Start it from the Riot Client.".into())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|h, _, _| { if let Some(w) = h.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); } }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(update::Pending::default())
        .setup(|a| {
            let store = Store::load(&a.path().app_data_dir()?)?;
            a.manage(App { store: Mutex::new(store), busy: AtomicBool::new(false), stop: Arc::default() });
            // okno pokazuje się po wczytaniu; gdyby coś się zacięło, i tak je pokaż
            if let Some(w) = a.get_webview_window("main") { std::thread::spawn(move || { std::thread::sleep(Duration::from_secs(4)); let _ = w.show(); }); }
            let h = a.handle().clone();
            update::watch(h.clone());
            std::thread::spawn(move || watch(h));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![state, account_login, save_account, delete_account, save_options, set_main, read_settings, save_settings, restore_settings, refresh_ranks, login, cancel_login, update::update_ready, update::install_update])
        .run(tauri::generate_context!())
        .expect("ALTSET failed to start");
}
