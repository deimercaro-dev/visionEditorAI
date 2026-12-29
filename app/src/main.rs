#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ordenes;

use ordenes::Abierto;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Abierto::default())
        .invoke_handler(tauri::generate_handler![
            ordenes::al_iniciar,
            ordenes::elegir_video,
            ordenes::elegir_version,
            ordenes::leer,
            ordenes::crear_nota,
            ordenes::responder_nota,
            ordenes::descartar_nota,
            ordenes::reabrir_nota,
            ordenes::borrar_nota,
            ordenes::ruta_servidor,
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo abrir la ventana");
}
