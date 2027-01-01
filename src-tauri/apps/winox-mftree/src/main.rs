#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    winox_tauri::run(tauri::generate_context!(), winox_tauri::Product::Mftree)
        .expect("Winox mftree could not start");
}
