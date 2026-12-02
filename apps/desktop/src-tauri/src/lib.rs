mod commands;
mod workspace;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::open_workspace,
            commands::list_recent_workspaces
        ])
        .run(tauri::generate_context!())
        .expect("failed to run CORE-SMART");
}
