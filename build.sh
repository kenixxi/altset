#!/bin/sh
# składa ALTSET.exe i instalator na Linuksie; na Windowsie wystarczy: npm i && npx tauri build
export PATH="$(rustc --print sysroot)/bin:$(echo "$PATH" | tr ':' '\n' | grep -v '\.cargo/bin' | paste -sd:)" RUSTC_BOOTSTRAP=1 CARGO_UNSTABLE_BUILD_STD=std,panic_abort
exec npx tauri build --target x86_64-pc-windows-gnu
