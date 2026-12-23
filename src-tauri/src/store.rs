use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

pub const MAX_ACCOUNTS: usize = 10;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rank {
    pub tier: i64,
    pub rr: i64,
    pub change: Option<i64>,
    pub peak: Option<i64>,
    pub updated: u64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    pub id: String,
    pub login: String,
    /// zaszyfrowane przez Windowsa, nigdy nie idzie do okna aplikacji
    pub secret: String,
    pub name: String,
    pub tag: String,
    pub region: String,
    pub note: String,
    pub puuid: String,
    pub level: Option<i64>,
    pub card: String,
    pub rank: Option<Rank>,
    pub last_login: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub launch_game: bool,
    pub riot_path: String,
}
impl Default for Options {
    fn default() -> Self { Self { launch_game: true, riot_path: String::new() } }
}

/// Kopiowanie ustawień gry z głównego konta.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Copy {
    /// użytkownik obejrzał ustawienia i je zatwierdził; bez tego nic się nie kopiuje
    pub confirmed: bool,
    /// poprawki z ALTSET czekają na zapis na głównym koncie
    pub push_main: bool,
    pub read_at: u64,
    /// część -> czy kopiować; brak wpisu znaczy tak
    pub parts: std::collections::BTreeMap<String, bool>,
    /// konta wyłączone z kopiowania
    pub off: Vec<String>,
    /// konta, które przy następnym logowaniu mają odzyskać własne ustawienia
    pub restore: Vec<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub accounts: Vec<Account>,
    pub options: Options,
    /// główne konto: z niego czytamy ustawienia gry
    #[serde(alias = "source")]
    pub main: String,
    pub copy: Copy,
}

pub struct Store { path: PathBuf, pub dir: PathBuf, pub data: Data }

impl Store {
    pub fn load(dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(dir).map_err(|e| format!("Could not create the data folder: {e}"))?;
        let path = dir.join("accounts.json");
        let data = match fs::read(&path) {
            Ok(b) => match serde_json::from_slice(&b) {
                Ok(d) => d,
                Err(_) => {
                    // nie nadpisuj uszkodzonego pliku, odłóż go na bok
                    let _ = fs::rename(&path, dir.join(format!("accounts-damaged-{}.json", now())));
                    Data::default()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data::default(),
            Err(e) => return Err(format!("Could not read the accounts: {e}")),
        };
        Ok(Self { path, dir: dir.into(), data })
    }
    pub fn save(&self) -> Result<(), String> {
        let tmp = self.path.with_extension("tmp");
        let bytes = serde_json::to_vec_pretty(&self.data).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, &self.path)).map_err(|e| format!("Could not save the changes: {e}"))
    }
    pub fn get(&self, id: &str) -> Result<&Account, String> {
        self.data.accounts.iter().find(|a| a.id == id).ok_or_else(|| "This account no longer exists.".into())
    }
    pub fn get_mut(&mut self, id: &str) -> Result<&mut Account, String> {
        self.data.accounts.iter_mut().find(|a| a.id == id).ok_or_else(|| "This account no longer exists.".into())
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn older_file_keeps_its_main() {
        let d: Data = serde_json::from_str(r#"{"accounts":[],"source":"abc","game_settings":{"x":1}}"#).unwrap();
        assert_eq!(d.main, "abc");
        assert!(!d.copy.confirmed);
    }
    #[test]
    fn saves_and_survives_a_broken_file() {
        let d = std::env::temp_dir().join(format!("altset-test-{}", std::process::id()));
        let mut s = Store::load(&d).unwrap();
        s.data.accounts.push(Account { id: "a".into(), name: "X".into(), ..Default::default() });
        s.save().unwrap();
        s.save().unwrap(); // nadpisanie istniejącego pliku
        assert_eq!(Store::load(&d).unwrap().get("a").unwrap().name, "X");
        fs::write(d.join("accounts.json"), b"{nie json").unwrap();
        assert!(Store::load(&d).unwrap().data.accounts.is_empty());
        assert!(fs::read_dir(&d).unwrap().any(|f| f.unwrap().file_name().to_string_lossy().contains("damaged")));
        fs::remove_dir_all(&d).unwrap();
    }
}
