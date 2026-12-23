//! Aktualizacje: ALTSET sam sprawdza wydania na GitHubie, pobiera nowe w tle i czeka na jedno kliknięcie.
//! Paczka bez podpisu z naszego klucza nie przejdzie, więc nikt nie podmieni jej po drodze.
use serde_json::{json, Value};
use std::{sync::{Mutex, atomic::Ordering}, time::Duration};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct Pending(Mutex<Option<(Update, Vec<u8>)>>);

impl Pending {
    fn version(&self) -> Option<String> { self.0.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(u, _)| u.version.clone()) }
}

#[tauri::command]
pub fn update_ready(p: State<Pending>) -> Value { json!(p.version()) }

pub fn watch(h: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            // brak internetu albo wydania to nie błąd dla gracza: spróbuj następnym razem
            let _ = fetch(&h).await;
            let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(Duration::from_secs(30 * 60))).await;
        }
    });
}

async fn fetch(h: &AppHandle) -> tauri_plugin_updater::Result<()> {
    let Some(u) = h.updater()?.check().await? else { return Ok(()) };
    let p = h.state::<Pending>();
    if p.version().as_deref() == Some(u.version.as_str()) { return Ok(()) }
    let bytes = u.download(|_, _| {}, || {}).await?;
    let version = u.version.clone();
    *p.0.lock().unwrap_or_else(|e| e.into_inner()) = Some((u, bytes));
    let _ = h.emit("update", version);
    Ok(())
}

/// Podmienia apkę i włącza ją od nowa. Na Windowsie po udanym starcie instalatora ten proces się kończy.
#[tauri::command]
pub async fn install_update(h: AppHandle) -> Result<(), String> {
    if h.state::<crate::App>().busy.load(Ordering::SeqCst) { return Err("Finish signing in first, then update.".into()) }
    let Some((u, bytes)) = h.state::<Pending>().0.lock().unwrap_or_else(|e| e.into_inner()).take() else { return Err("There is no update to install.".into()) };
    let res = u.install(&bytes);
    if let Err(e) = res {
        *h.state::<Pending>().0.lock().unwrap_or_else(|e| e.into_inner()) = Some((u, bytes));
        return Err(format!("The update did not install: {e}"));
    }
    h.restart()
}
