//! Lokalne API Riot Client (127.0.0.1) i odczyt rang.
use crate::store::{now, Rank};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::Value;
use std::{io::{Read, Write}, path::PathBuf, sync::Mutex, time::{Duration, Instant}};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const PLATFORM: &str = r#"{"platformType":"PC","platformOS":"Windows","platformOSVersion":"10.0.19042.1.256.64bit","platformChipset":"Unknown"}"#;

fn agent(secs: u64, local: bool) -> ureq::Agent {
    ureq::Agent::config_builder()
        // certyfikat klienta Riota jest samopodpisany, ale to połączenie nie wychodzi z komputera
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls)
            // certyfikaty z Windowsa; wbudowana lista Mozilli odrzuca część stron, bo Windows układa inny łańcuch
            .root_certs(RootCerts::PlatformVerifier).disable_verification(local).build())
        .timeout_global(Some(Duration::from_secs(secs)))
        .http_status_as_error(false)
        .user_agent(concat!("ALTSET/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

pub struct Local { base: String, auth: String }

pub struct Session { pub puuid: String, access: String, entitlements: String }

impl Local {
    pub fn connect() -> Option<Self> {
        let p = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Riot Games\Riot Client\Config\lockfile");
        Self::from_lockfile(&std::fs::read_to_string(p).ok()?)
    }
    fn from_lockfile(s: &str) -> Option<Self> {
        let p: Vec<&str> = s.trim().split(':').collect();
        let (port, pass, proto) = (p.get(2)?.parse::<u16>().ok()?, p.get(3)?, p.get(4)?);
        Some(Self { base: format!("{proto}://127.0.0.1:{port}"), auth: format!("Basic {}", B64.encode(format!("riot:{pass}"))) })
    }
    fn get(&self, path: &str) -> Option<Value> {
        let mut r = agent(5, true).get(format!("{}{path}", self.base)).header("Authorization", &self.auth).call().ok()?;
        (r.status() == 200).then(|| r.body_mut().read_json().ok()).flatten()
    }
    /// login zalogowanego konta
    pub fn username(&self) -> Option<String> {
        self.get("/riot-client-auth/v1/userinfo")?.get("preferred_username")?.as_str().map(Into::into)
    }
    /// nick i tag zalogowanego konta
    pub fn alias(&self) -> Option<(String, String)> {
        let v = self.get("/player-account/aliases/v1/active")?;
        Some((v["game_name"].as_str()?.into(), v["tag_line"].as_str()?.into()))
    }
    pub fn signed_in(&self) -> bool { self.alias().is_some() || self.username().is_some() }
    pub fn needs_code(&self) -> bool {
        self.get("/rso-authenticator/v1/authentication").is_some_and(|v| v["type"] == "multifactor")
    }
    pub fn logout(&self) -> bool {
        agent(20, true).delete(format!("{}/rso-auth/v1/session", self.base)).header("Authorization", &self.auth).call()
            .is_ok_and(|r| r.status().is_success())
    }
    pub fn launchable(&self) -> Option<bool> {
        self.get("/patch-proxy/v2/patch-states/products/valorant/patchlines/live")?["launchable"].as_bool()
    }
    pub fn launch(&self) -> bool {
        agent(45, true).post(format!("{}/product-launcher/v1/products/valorant/patchlines/live", self.base))
            .header("Authorization", &self.auth).send_empty().is_ok_and(|r| r.status().is_success())
    }
    pub fn session(&self) -> Option<Session> {
        let v = self.get("/entitlements/v1/token")?;
        Some(Session { puuid: v["subject"].as_str()?.into(), access: v["accessToken"].as_str()?.into(), entitlements: v["token"].as_str()?.into() })
    }
}

fn shard(region: &str) -> &str { match region { "latam" | "br" => "na", r => r } }

/// Rangi prosto z serwerów Riota, na sesji zalogowanego konta.
pub struct Direct { s: Session, version: String, act: std::collections::HashMap<String, Option<String>> }

impl Direct {
    pub fn new(s: Session) -> Result<Self, String> {
        let version = game_version()?;
        Ok(Self { s, version, act: Default::default() })
    }
    fn get(&self, url: String) -> Result<Value, String> {
        let mut r = agent(12, false).get(url)
            .header("Authorization", format!("Bearer {}", self.s.access))
            .header("X-Riot-Entitlements-JWT", &self.s.entitlements)
            .header("X-Riot-ClientVersion", &self.version)
            .header("X-Riot-ClientPlatform", B64.encode(PLATFORM))
            .call().map_err(|_| "Riot’s server is not responding. Try again in a moment.")?;
        if r.status() != 200 { return Err(format!("Riot did not return the rank (error {}). Try again in a moment.", r.status().as_u16())); }
        r.body_mut().read_json().map_err(|_| "Riot sent an unreadable response.".into())
    }
    /// poziom i karta gracza zalogowanego konta
    pub fn profile(&self, region: &str) -> (Option<i64>, Option<String>) {
        self.get(format!("https://pd.{}.a.pvp.net/personalization/v2/players/{}/playerloadout", shard(region), self.s.puuid)).map(|v| parse_profile(&v)).unwrap_or_default()
    }
    pub fn rank(&mut self, puuid: &str, region: &str) -> Result<Rank, String> {
        let sh = shard(region).to_string();
        if !self.act.contains_key(&sh) {
            let act = self.get(format!("https://shared.{sh}.a.pvp.net/content-service/v3/content")).ok().and_then(|v| active_act(&v));
            self.act.insert(sh.clone(), act);
        }
        let v = self.get(format!("https://pd.{sh}.a.pvp.net/mmr/v1/players/{puuid}"))?;
        Ok(parse_mmr(&v, self.act[&sh].as_deref()))
    }
}

/// Wersja gry potrzebna serwerom Riota. Zmienia się tylko z łatką, więc pytamy najwyżej raz na godzinę.
fn game_version() -> Result<String, String> {
    static LAST: Mutex<Option<(String, Instant)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((v, t)) = last.as_ref() { if t.elapsed() < Duration::from_secs(3600) { return Ok(v.clone()) } }
    let online = agent(12, false).get("https://valorant-api.com/v1/version").call()
        .and_then(|mut r| r.body_mut().read_json::<Value>()).map_err(|e| e.to_string())
        .and_then(|v| v["data"]["riotClientVersion"].as_str().map(String::from).ok_or_else(|| "unexpected response".into()));
    // zapas: gra sama zapisuje swoją wersję w logu
    let v = match online {
        Ok(v) => v,
        Err(e) => version_from_log().ok_or_else(|| format!("Could not check the VALORANT version ({e})."))?,
    };
    *last = Some((v.clone(), Instant::now()));
    Ok(v)
}

fn version_from_log() -> Option<String> {
    let p = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"VALORANT\Saved\Logs\ShooterGame.log");
    parse_log(&String::from_utf8_lossy(&std::fs::read(p).ok()?))
}

/// „CI server version: release-11.11-5-1234567” zamienia na „release-11.11-shipping-5-1234567”
fn parse_log(log: &str) -> Option<String> {
    let v = log.lines().rev().find_map(|l| l.split_once("CI server version: "))?.1.trim();
    let mut p: Vec<&str> = v.split('-').collect();
    if p.len() < 4 { return None }
    if p[2] != "shipping" { p.insert(2, "shipping") }
    Some(p.join("-"))
}

fn parse_profile(v: &Value) -> (Option<i64>, Option<String>) {
    let i = &v["Identity"];
    (i["AccountLevel"].as_i64().filter(|l| *l > 0), i["PlayerCardID"].as_str().filter(|c| is_uuid(c)).map(Into::into))
}

fn active_act(v: &Value) -> Option<String> {
    v["Seasons"].as_array()?.iter().find(|s| s["IsActive"] == true && s["Type"] == "act")?["ID"].as_str().map(Into::into)
}

/// Akty sprzed Epizodu 5 (czerwiec 2022). Nie było wtedy Ascendanta, więc 21-23 to Immortal, a 24 to Radiant.
const BEFORE_ASCENDANT: [&str; 12] = [
    "3f61c772-4560-cd3f-5d3f-a7ab5abda6b3", "0530b9c4-4980-f2ee-df5d-09864cd00542", "46ea6166-4573-1128-9cea-60a15640059b",
    "97b6e739-44cc-ffa7-49ad-398ba502ceb0", "ab57ef51-4e59-da91-cc8d-51a5a2b9b8ff", "52e9749a-429b-7060-99fe-4595426a0cf7",
    "2a27e5d2-4d30-c9e2-b15a-93b8909a442c", "4cb622e1-4244-6da3-7276-8daaf1c01be2", "a16955a5-4ad0-f761-5e9e-389df1c892fb",
    "573f53ac-41a5-3a7d-d9ce-d6a6298e5704", "d929bc38-4ab6-7da4-94f0-ee84f8ac141e", "3e47230a-463c-a301-eb7d-67bb60357d4f",
];

/// Numer rangi z danego aktu przeliczony na dzisiejszą numerację.
fn today_tier(act: &str, tier: i64) -> i64 {
    if tier > 20 && BEFORE_ASCENDANT.iter().any(|a| a.eq_ignore_ascii_case(act)) { tier + 3 } else { tier }
}

fn parse_mmr(v: &Value, act: Option<&str>) -> Rank {
    let last = &v["LatestCompetitiveUpdate"];
    let seasons = v["QueueSkills"]["competitive"]["SeasonalInfoBySeasonID"].as_object();
    let played_now = act.is_none() || last["SeasonID"].as_str() == act;
    let (tier, rr) = match act.and_then(|a| seasons?.get(a)) {
        Some(s) => (s["CompetitiveTier"].as_i64().unwrap_or(0), s["RankedRating"].as_i64().unwrap_or(0)),
        None if act.is_none() => (last["TierAfterUpdate"].as_i64().unwrap_or(0), last["RankedRatingAfterUpdate"].as_i64().unwrap_or(0)),
        None => (0, 0),
    };
    let peak = seasons.and_then(|m| m.iter().flat_map(|(act, s)| {
        // klucze WinsByTier to rangi, na których konto coś wygrało
        let wins = s["WinsByTier"].as_object().and_then(|w| w.keys().filter_map(|k| k.parse::<i64>().ok()).max());
        [s["CompetitiveTier"].as_i64(), wins].map(|t| t.map(|t| today_tier(act, t)))
    }).flatten().max()).filter(|t| *t > 2);
    Rank { tier: if tier < 3 { 0 } else { tier }, rr, change: played_now.then(|| last["RankedRatingEarned"].as_i64()).flatten(), peak, updated: now() }
}

pub const REGIONS: [&str; 6] = ["eu", "na", "ap", "kr", "br", "latam"];
pub fn is_uuid(s: &str) -> bool { s.len() == 36 && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') }

// ustawienia Valoranta na serwerze Riota: base64 ze spakowanego JSON-a

const PREFS: &str = "Ares.PlayerSettings";

pub fn pack(v: &Value) -> Result<String, String> {
    let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    e.write_all(v.to_string().as_bytes()).and_then(|_| e.finish()).map(|b| B64.encode(b)).map_err(|e| e.to_string())
}
pub fn unpack(s: &str) -> Option<Value> {
    let mut out = vec![];
    flate2::read::DeflateDecoder::new(&B64.decode(s.trim()).ok()?[..]).take(16 << 20).read_to_end(&mut out).ok()?;
    serde_json::from_slice::<Value>(&out).ok().filter(Value::is_object)
}

fn prefs(s: &Session, region: &str, put: Option<&Value>) -> Result<Option<Value>, String> {
    let (eu, us) = ("https://player-preferences-euc1.pp.sgp.pvp.net", "https://player-preferences-usw2.pp.sgp.pvp.net");
    let hosts = if region == "eu" { [eu, us] } else { [us, eu] };
    let version = game_version().unwrap_or_default();
    let mut last = String::new();
    let mut missing = false;
    for host in hosts {
        let a = agent(20, false);
        let auth = format!("Bearer {}", s.access);
        let platform = B64.encode(PLATFORM);
        let res = match put {
            None => a.get(format!("{host}/playerPref/v3/getPreference/{PREFS}")).header("Authorization", &auth).header("X-Riot-Entitlements-JWT", &s.entitlements)
                .header("X-Riot-ClientVersion", &version).header("X-Riot-ClientPlatform", &platform).call(),
            Some(body) => a.put(format!("{host}/playerPref/v3/savePreference")).header("Authorization", &auth).header("X-Riot-Entitlements-JWT", &s.entitlements)
                .header("X-Riot-ClientVersion", &version).header("X-Riot-ClientPlatform", &platform).send_json(body),
        };
        match res {
            Ok(mut r) => match r.status().as_u16() {
                200..=299 => return r.body_mut().read_json().map(Some).map_err(|e| format!("Riot’s settings server sent an unreadable response ({e}).")),
                c @ (401 | 403) => return Err(format!("Riot’s settings server refused the request (error {c}). Sign in again.")),
                404 => missing = true,
                c => last = format!("Riot’s settings server returned error {c}. Try again in a moment."),
            },
            Err(e) => last = format!("Riot’s settings server is not responding ({e})."),
        }
    }
    if missing && last.is_empty() { Ok(None) } else { Err(last) }
}
/// None: konto nie ma jeszcze żadnych ustawień.
pub fn prefs_get(s: &Session, region: &str) -> Result<Option<Value>, String> {
    let Some(v) = prefs(s, region, None)? else { return Ok(None) };
    match v["data"].as_str() {
        None | Some("") => Ok(None),
        Some(d) => unpack(d).map(Some).ok_or_else(|| "Riot changed the format of game settings. ALTSET left everything as it was.".into()),
    }
}
pub fn prefs_put(s: &Session, region: &str, v: &Value) -> Result<(), String> {
    prefs(s, region, Some(&serde_json::json!({ "type": PREFS, "data": pack(v)? })))?.map(|_| ()).ok_or_else(|| "Riot’s settings server did not accept the settings.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn settings_format() {
        let v = json!({"floatSettings":[{"settingEnum":"EAresFloatSettingName::MouseSensitivity","value":0.4749999940395355}],"stringSettings":[{"value":"zażółć"}]});
        assert_eq!(unpack(&pack(&v).unwrap()).unwrap(), v);
        // to samo spakowane przez zlib w Pythonie
        assert_eq!(unpack("q1ZKVLJSSlKqBQA=").unwrap(), json!({"a": "b"}));
        assert!(unpack("smieci!").is_none());
    }
    #[test]
    fn lockfile() {
        let l = Local::from_lockfile("Riot Client:1234:51234:sekret:https\n").unwrap();
        assert_eq!(l.base, "https://127.0.0.1:51234");
        assert!(Local::from_lockfile("smieci").is_none());
    }
    #[test]
    fn direct_rank() {
        let v = json!({"LatestCompetitiveUpdate":{"SeasonID":"now","TierAfterUpdate":14,"RankedRatingAfterUpdate":61,"RankedRatingEarned":-17},
          "QueueSkills":{"competitive":{"SeasonalInfoBySeasonID":{"now":{"CompetitiveTier":14,"RankedRating":61,"WinsByTier":{"13":4,"15":1}},"old":{"CompetitiveTier":18,"RankedRating":3,"WinsByTier":null}}}}});
        let r = parse_mmr(&v, Some("now"));
        assert_eq!((r.tier, r.rr, r.change, r.peak), (14, 61, Some(-17), Some(18)));
        // nowy akt, jeszcze bez meczu: bez rangi i bez starej zmiany RR
        let r = parse_mmr(&v, Some("new"));
        assert_eq!((r.tier, r.rr, r.change), (0, 0, None));
        // nie znamy aktu: ostatni znany wynik
        assert_eq!(parse_mmr(&v, None).tier, 14);
        // konto bez rankedów
        let r = parse_mmr(&json!({"LatestCompetitiveUpdate":null,"QueueSkills":{"competitive":{"SeasonalInfoBySeasonID":null}}}), Some("now"));
        assert_eq!((r.tier, r.peak), (0, None));
    }
    #[test]
    fn peak_from_before_ascendant() {
        let v = json!({"LatestCompetitiveUpdate":null,"QueueSkills":{"competitive":{"SeasonalInfoBySeasonID":{
            "573f53ac-41a5-3a7d-d9ce-d6a6298e5704":{"CompetitiveTier":22,"RankedRating":10,"WinsByTier":{"20":3,"23":2}},
            "new":{"CompetitiveTier":21,"RankedRating":40,"WinsByTier":{"21":9}}}}}});
        let r = parse_mmr(&v, Some("new"));
        assert_eq!((r.tier, r.peak), (21, Some(26))); // dziś Ascendant 1, kiedyś Immortal 3
        assert_eq!(today_tier("573f53ac-41a5-3a7d-d9ce-d6a6298e5704", 20), 20); // Diamond 3 bez zmian
        assert_eq!(today_tier("573f53ac-41a5-3a7d-d9ce-d6a6298e5704", 24), 27); // Radiant
    }
    #[test]
    fn version_in_log() {
        assert_eq!(parse_log("a\r\n[2026] LogShooter: Display: CI server version: release-11.11-5-1234567\r\nb").unwrap(), "release-11.11-shipping-5-1234567");
        assert!(parse_log("nic").is_none());
    }
    #[test]
    fn card_and_level() {
        let v = json!({"Identity":{"PlayerCardID":"9fb348bc-41a0-91ad-8a3e-818035c4e561","AccountLevel":187,"HideAccountLevel":false}});
        assert_eq!(parse_profile(&v), (Some(187), Some("9fb348bc-41a0-91ad-8a3e-818035c4e561".into())));
        assert_eq!(parse_profile(&json!({"Identity":{"PlayerCardID":"x)","AccountLevel":0}})), (None, None));
    }
}
