mod board;
mod canvas;
mod cockpit;
mod commands;
mod dashboard;
mod decision;
mod m7;
mod onboard;
mod projects;
mod resources;
mod review;
mod search;
mod wizard;
mod workspace;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::open_workspace,
            commands::list_recent_workspaces,
            commands::list_projects,
            commands::add_existing_project,
            commands::open_saved_project,
            commands::reconnect_project,
            commands::forget_project_path,
            commands::create_project,
            commands::start_project,
            commands::rename_project,
            commands::update_project_start,
            commands::ideation_status,
            commands::ensure_ideation,
            commands::ideation_canvas_load,
            commands::ideation_canvas_save,
            commands::ideation_canvas_add_image,
            commands::ideation_canvas_image,
            commands::ideation_resources_list,
            commands::ideation_resource_add,
            commands::ideation_resource_content,
            commands::ideation_resource_delete,
            commands::ideation_resource_open,
            commands::ideation_resource_show_folder,
            commands::cockpit_view,
            commands::dashboard_view,
            commands::board_view,
            commands::search_view,
            commands::search_rebuild,
            commands::search_open,
            commands::folder_board_view,
            commands::session_view,
            commands::decision_memory_view,
            commands::companion_ask,
            commands::onboard_scan,
            commands::board_setup_scan,
            commands::board_setup_save,
            commands::onboard_distinct,
            commands::onboard_preview,
            commands::decision_target,
            commands::propose_decision,
            commands::status_preview,
            commands::propose_status,
            commands::approve_decision,
            commands::reject_decision,
            commands::review_queue,
            commands::git_indicator,
            commands::list_wizard_packs,
            commands::build_wizard_manifest,
            commands::save_wizard_manifest,
            commands::export_wizard_manifest,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run CORE-SMART");
}
