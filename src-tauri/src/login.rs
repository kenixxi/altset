//! Logowanie: klient Riota startuje czysto, ALTSET wpisuje login i hasło w jego okno (UI Automation),
//! a resztę (captcha, kod z maila) robi człowiek w oknie Riota.
//! Sposób wypełniania pól za projektem LeagueLogin (MIT, © 2026 Jakob Duus Terkelsen).
use std::{path::PathBuf, sync::atomic::{AtomicBool, Ordering}};

pub const CANCELLED: &str = "Sign-in cancelled";

pub fn find_client(custom: &str) -> Option<PathBuf> {
    let ok = |p: PathBuf| p.is_file().then_some(p);
    if !custom.is_empty() {
        let p = PathBuf::from(custom);
        return ok(p.clone()).or_else(|| ok(p.join("RiotClientServices.exe")));
    }
    let list = PathBuf::from(std::env::var_os("ProgramData")?).join(r"Riot Games\RiotClientInstalls.json");
    let v: serde_json::Value = std::fs::read(list).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    ["rc_default", "rc_live"].iter().filter_map(|k| v[k].as_str()).find_map(|p| ok(PathBuf::from(p)))
        .or_else(|| ok(PathBuf::from(r"C:\Riot Games\Riot Client\RiotClientServices.exe")))
}

pub fn check(stop: &AtomicBool) -> Result<(), String> {
    if stop.load(Ordering::Relaxed) { Err(CANCELLED.into()) } else { Ok(()) }
}

#[cfg(not(windows))]
mod win {
    use super::*;
    pub fn game_running() -> bool { false }
    pub fn close_game() {}
    pub fn valorant_running() -> bool { false }
    pub fn sign_in(_: &std::path::Path, _: &str, _: &str, _: &AtomicBool, _: &dyn Fn(&str)) -> Result<(), String> { Err("Signing in only works on Windows.".into()) }
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::riot::Local;
    use std::{os::windows::process::CommandExt, path::Path, process::Command, thread::sleep, time::{Duration, Instant}};
    use windows::{core::{BOOL, BSTR}, Win32::{Foundation::*, System::{Com::*, Diagnostics::ToolHelp::*}, UI::{Accessibility::*, WindowsAndMessaging::*}}};
    use zeroize::Zeroizing;

    const GAMES: [&str; 5] = ["VALORANT-Win64-Shipping.exe", "VALORANT.exe", "LeagueClient.exe", "LeagueClientUx.exe", "League of Legends.exe"];
    const CLIENT: [&str; 3] = ["Riot Client.exe", "RiotClientUx.exe", "RiotClientServices.exe"];
    const QUIET: u32 = 0x0800_0000; // bez czarnego okna konsoli
    fn ms(n: u64) -> Duration { Duration::from_millis(n) }

    fn pids(names: &[&str]) -> Vec<u32> {
        let mut out = vec![];
        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
            let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(snap, &mut e).is_ok();
            while more {
                let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
                let name = String::from_utf16_lossy(&e.szExeFile[..n]);
                if names.iter().any(|x| x.eq_ignore_ascii_case(&name)) { out.push(e.th32ProcessID) }
                more = Process32NextW(snap, &mut e).is_ok();
            }
            let _ = CloseHandle(snap);
        }
        out
    }
    fn kill(names: &[&str]) {
        for n in names {
            if !pids(&[n]).is_empty() { let _ = Command::new("taskkill").args(["/F", "/IM", n]).creation_flags(QUIET).output(); }
        }
        let t = Instant::now();
        while !pids(names).is_empty() && t.elapsed() < ms(6000) { sleep(ms(150)) }
    }
    pub fn game_running() -> bool { !pids(&GAMES).is_empty() }
    pub fn close_game() { kill(&GAMES) }
    pub fn valorant_running() -> bool { !pids(&GAMES[..1]).is_empty() }

    fn window() -> Option<HWND> {
        struct C { pids: Vec<u32>, hit: Option<HWND> }
        unsafe extern "system" fn cb(h: HWND, l: LPARAM) -> BOOL {
            let c = &mut *(l.0 as *mut C);
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let mut t = [0u16; 64];
            let n = GetWindowTextW(h, &mut t) as usize;
            if c.pids.contains(&pid) && IsWindowVisible(h).as_bool() && String::from_utf16_lossy(&t[..n]) == "Riot Client" { c.hit = Some(h); return BOOL(0) }
            BOOL(1)
        }
        let mut c = C { pids: pids(&CLIENT), hit: None };
        if c.pids.is_empty() { return None }
        unsafe { let _ = EnumWindows(Some(cb), LPARAM(&mut c as *mut C as isize)); }
        c.hit
    }
    fn front() {
        if let Some(h) = window() { unsafe { if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } let _ = SetForegroundWindow(h); } }
    }

    struct Form { user: IUIAutomationElement, pass: IUIAutomationElement }
    struct Ui { auto: IUIAutomation }
    impl Ui {
        fn new() -> Result<Self, String> {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map(|auto| Self { auto }).map_err(|e| format!("Windows did not allow access to the Riot window: {e}"))
            }
        }
        fn by_id(&self, root: &IUIAutomationElement, id: &str) -> Option<IUIAutomationElement> {
            unsafe {
                let c = self.auto.CreatePropertyCondition(UIA_AutomationIdPropertyId, &BSTR::from(id).into()).ok()?;
                root.FindFirst(TreeScope_Descendants, &c).ok()
            }
        }
        fn form(&self, h: HWND) -> Option<Form> {
            let root = unsafe { self.auto.ElementFromHandle(h).ok()? };
            Some(Form { user: self.by_id(&root, "username")?, pass: self.by_id(&root, "password")? })
        }
        /// przycisk logowania to jedyny aktywny przycisk bez nazwy
        fn press_sign_in(&self, h: HWND) {
            unsafe {
                let Ok(root) = self.auto.ElementFromHandle(h) else { return };
                let Ok(c) = self.auto.CreatePropertyCondition(UIA_ControlTypePropertyId, &UIA_ButtonControlTypeId.0.into()) else { return };
                let Ok(all) = root.FindAll(TreeScope_Descendants, &c) else { return };
                let hits: Vec<_> = (0..all.Length().unwrap_or(0)).filter_map(|i| all.GetElement(i).ok())
                    .filter(|b| b.CurrentName().is_ok_and(|n| n.to_string().trim().is_empty()) && b.CurrentIsEnabled().is_ok_and(|e| e.as_bool())).collect();
                if let [b] = hits.as_slice() {
                    if let Ok(p) = b.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) { let _ = p.Invoke(); }
                }
            }
        }
    }
    fn set(el: &IUIAutomationElement, v: &str) -> bool {
        let w: Zeroizing<Vec<u16>> = Zeroizing::new(v.encode_utf16().collect());
        unsafe { el.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).and_then(|p| p.SetValue(&BSTR::from_wide(&w))).is_ok() }
    }
    fn enter(top: HWND) {
        unsafe {
            let mut g = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let to = if GetGUIThreadInfo(GetWindowThreadProcessId(top, None), &mut g).is_ok() && !g.hwndFocus.is_invalid() { g.hwndFocus } else { top };
            for (m, l) in [(WM_KEYDOWN, 0x001C_0001u32), (WM_CHAR, 0x001C_0001), (WM_KEYUP, 0xC01C_0001)] { let _ = PostMessageW(Some(to), m, WPARAM(13), LPARAM(l as i32 as isize)); }
        }
    }

    pub fn sign_in(exe: &Path, login: &str, pass: &str, stop: &AtomicBool, say: &dyn Fn(&str)) -> Result<(), String> {
        let is_me = |u: &str| u.eq_ignore_ascii_case(login);
        if let Some(l) = Local::connect() {
            match l.username() {
                Some(u) if is_me(&u) => return Ok(()),
                Some(_) => { say("Signing out the previous account"); l.logout(); sleep(ms(700)) }
                None => {}
            }
        }
        check(stop)?;
        kill(&CLIENT);
        say("Starting the Riot Client");
        Command::new(exe).spawn().map_err(|e| format!("Could not start the Riot Client: {e}"))?;

        let ui = Ui::new()?;
        let start = Instant::now();
        let mut limit = Duration::from_secs(120);
        let (mut seen, mut sent, mut pressed, mut told, mut code, mut kicked): (Option<Instant>, Option<Instant>, bool, bool, bool, bool) = (None, None, false, false, false, false);
        loop {
            check(stop)?;
            if start.elapsed() > limit {
                return Err(if sent.is_some() { "Riot did not confirm the sign-in. Check the username and password in Edit account, or the captcha in the Riot window." } else { "The Riot sign-in window did not appear. Open the Riot Client yourself and try again." }.into());
            }
            if let Some(l) = Local::connect() {
                match l.username() {
                    Some(u) if is_me(&u) => return Ok(()),
                    // po naszym wpisaniu zalogowało się konto o innej nazwie logowania (np. zmienionej): przyjmij je
                    Some(_) if sent.is_some() => return Ok(()),
                    // „Nie wylogowuj mnie” wpuściło inne konto
                    Some(_) if !kicked => { kicked = true; say("Signing out the previous account"); l.logout(); sleep(ms(700)); continue }
                    _ => {}
                }
                if sent.is_some() && !code && l.needs_code() {
                    code = true; limit = start.elapsed() + Duration::from_secs(600);
                    say("Riot sent a code. Enter it in the Riot Client window to continue"); front();
                }
            }
            if let (Some(h), false) = (window(), code) {
                match (ui.form(h), sent) {
                    (Some(f), None) => {
                        // chwila na wczytanie captchy, inaczej Riot odrzuca pierwszą próbę
                        if seen.get_or_insert_with(Instant::now).elapsed() > ms(2500) {
                            say("Filling in the Riot sign-in window");
                            if set(&f.user, login) { sleep(ms(150));
                                if set(&f.pass, pass) { sleep(ms(200)); unsafe { let _ = f.pass.SetFocus(); } enter(h); sent = Some(Instant::now()) } }
                        }
                    }
                    // hasło wysyłamy tylko raz, żeby Riot nie zablokował konta za kolejne próby
                    (Some(_), Some(t)) if !pressed && t.elapsed() > ms(3500) => { pressed = true; ui.press_sign_in(h) }
                    (Some(_), Some(t)) if !told && t.elapsed() > ms(12000) => {
                        told = true; limit = start.elapsed() + Duration::from_secs(300);
                        say("Riot hasn’t let you in yet. Check its window for a captcha or a wrong password message"); front();
                    }
                    _ => {}
                }
            }
            sleep(ms(400));
        }
    }
}
pub use win::{close_game, game_running, sign_in, valorant_running};
