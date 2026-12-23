#!/bin/sh
# Składa wydanie: instalator, podpis i latest.json. Wszystkie trzy pliki trafiają do GitHub Releases pod tagiem vX.Y.Z.
# Klucz: TAURI_SIGNING_PRIVATE_KEY_PATH albo ../altset-klucz/altset.key. Nigdy nie wrzucaj go do repo.
set -e
cd "$(dirname "$0")"
export TAURI_SIGNING_PRIVATE_KEY="$(cat "${TAURI_SIGNING_PRIVATE_KEY_PATH:-../altset-klucz/altset.key}")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
./build.sh
V=$(node -p "require('./src-tauri/tauri.conf.json').version")
B=src-tauri/target/x86_64-pc-windows-gnu/release/bundle/nsis/ALTSET_${V}_x64-setup.exe
rm -rf out/release; mkdir -p out/release
cp "$B" "out/release/ALTSET-$V-setup.exe"
node -e '
const fs=require("fs"),[v,sig,notes]=process.argv.slice(1);
fs.writeFileSync("out/release/latest.json",JSON.stringify({version:v,notes:notes||"",pub_date:new Date().toISOString(),platforms:{"windows-x86_64":{signature:fs.readFileSync(sig,"utf8").trim(),url:`https://github.com/kenixxi/altset/releases/download/v${v}/ALTSET-${v}-setup.exe`}}},null,2))' "$V" "$B.sig" "$1"
ls -la out/release
