mod commands;
mod db;
mod eli;
mod models;
mod parser;
mod references;

use std::path::PathBuf;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed to get app data dir: {}", e))?;
            std::fs::create_dir_all(&app_dir)?;
            let db_path: PathBuf = app_dir.join("polish_law_viewer.db");
            let state = commands::app_state(db_path)
                .map_err(|e| format!("Failed to initialize state: {}", e))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_acts,
            commands::get_act,
            commands::get_article,
            commands::resolve_reference,
            commands::import_file,
            commands::import_from_eli,
            commands::delete_act,
            commands::get_settings,
            commands::save_settings,
            commands::search_acts_eli,
            commands::rescan_references,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
