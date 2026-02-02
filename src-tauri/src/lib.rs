// Minimal reproduction of keyboard bug
// The bug occurs simply from initializing tauri_plugin_dialog

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // THIS LINE CAUSES THE BUG - comment it out and keyboard works fine
        .plugin(tauri_plugin_dialog::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
