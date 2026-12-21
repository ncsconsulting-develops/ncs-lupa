// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "prueba-red")]
mod prueba_red;

fn main() {
    let constructor = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init());

    #[cfg(feature = "prueba-red")]
    let constructor = prueba_red::instalar(constructor);

    constructor
        .run(tauri::generate_context!())
        .expect("error al iniciar NCS Lupa");
}
