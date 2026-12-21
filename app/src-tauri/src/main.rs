// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod comandos;
#[cfg(feature = "prueba-red")]
mod prueba_red;

fn main() {
    // El mensaje de un pánico puede arrastrar texto de un documento: no se imprime nada de él.
    std::panic::set_hook(Box::new(|_| {}));
    let constructor = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(comandos::Estado::default())
        .invoke_handler(tauri::generate_handler![
            comandos::analizar,
            comandos::cancelar,
            comandos::exportar,
            comandos::mostrar_en_carpeta
        ]);

    #[cfg(feature = "prueba-red")]
    let constructor = prueba_red::instalar(constructor);

    constructor
        .run(tauri::generate_context!())
        .expect("error al iniciar NCS Lupa");
}
