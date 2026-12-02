mod commands;
mod decision;
mod review;
mod workspace;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::open_workspace,
            commands::list_recent_workspaces,
            commands::decision_target,
            commands::propose_decision,
            commands::approve_decision,
            commands::review_queue,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run CORE-SMART");
}
