# ALTSET

Konta Valoranta w jednym miejscu. Tauri 2: okno w `ui/` (HTML, CSS, JS), reszta w `src-tauri/src/` (Rust).

- `ui/main.js`: konta, okienka, zakładka App; `ui/settings.js`: zakładka Game settings; `ui/valorant.js`: nazwy i domyślne ustawień u Riota; `ui/crosshair.js`: podgląd celownika
- `src-tauri/src/login.rs`: logowanie w oknie Riota; `riot.rs`: lokalne API klienta i rangi; `secret.rs`: szyfrowanie haseł; `settings.rs`: odczyt z głównego konta i kopiowanie; `store.rs`: zapis na dysku; `update.rs`: aktualizacje
- `test/`: podgląd okna z przykładowymi kontami i testy

Budowanie na Windowsie: Rust, Node, potem `npm i` i `npx tauri build`.
Dane: `%APPDATA%\app.kenix.accounts\accounts.json`.

Sposób wypełniania okna logowania za [LeagueLogin](https://github.com/jduust/LeagueLogin), licencja MIT, © 2026 Jakob Duus Terkelsen.
ALTSET nie jest produktem Riot Games. Grafiki rang i kart należą do Riot Games.

## Aktualizacje

Apka co 30 minut sprawdza `latest.json` w najnowszym wydaniu repo `kenixxi/altset`, pobiera instalator w tle i pokazuje „Update now”.
Nowe wydanie: podnieś `version` w `src-tauri/tauri.conf.json` i `src-tauri/Cargo.toml`, odpal `./release.sh`, wrzuć oba pliki (`.exe` i `latest.json`) z `out/release/` do GitHub Releases z tagiem `vX.Y.Z`.
Klucz podpisu trzymaj poza repo. Bez niego nie wydasz aktualizacji dla już zainstalowanych kopii.

Układ ustawień Valoranta i zasady kopiowania za [ValorantCM](https://github.com/ItzRxg3/ValorantCM), licencja MIT, © 2026 ItzRxg3.
