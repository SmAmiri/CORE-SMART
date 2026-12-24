mod board;
mod cockpit;
mod commands;
mod dashboard;
mod decision;
mod design_ideation;
mod m7;
mod onboard;
mod projects;
mod review;
mod search;
mod wizard;
mod workshop;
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
            commands::remove_project,
            commands::create_project,
            commands::start_project,
            commands::rename_project,
            commands::update_project_start,
            commands::ideation_status,
            commands::ensure_ideation,
            commands::outline_view,
            commands::outline_save_summary,
            commands::outline_add_plan,
            commands::outline_save_plan,
            commands::workshop_load,
            commands::workshop_next_work,
            commands::workshop_suggest_pick,
            commands::workshop_compare_rows,
            commands::workshop_set_description,
            commands::workshop_add_idea,
            commands::workshop_rename_idea,
            commands::workshop_delete_idea,
            commands::workshop_set_tag,
            commands::workshop_set_scores,
            commands::workshop_set_parked,
            commands::workshop_set_picked,
            commands::workshop_link_ideas,
            commands::workshop_unlink_ideas,
            commands::workshop_set_section_text,
            commands::workshop_add_part,
            commands::workshop_rename_part,
            commands::workshop_set_part_shared,
            commands::workshop_delete_part,
            commands::workshop_set_note,
            commands::workshop_convert_to_plan,
            commands::workshop_record_conversion,
            commands::workshop_read_import_file,
            commands::workshop_export_report,
            commands::workshop_report,
            commands::workshop_instruction_text,
            commands::design_ideation_migrate,
            commands::design_ideation_list_designs,
            commands::design_ideation_get_design,
            commands::design_ideation_create_design,
            commands::design_ideation_update_design,
            commands::design_ideation_delete_design,
            commands::design_ideation_list_parts,
            commands::design_ideation_get_part,
            commands::design_ideation_create_part,
            commands::design_ideation_update_part,
            commands::design_ideation_attach_part,
            commands::design_ideation_detach_part,
            commands::design_ideation_delete_part,
            commands::design_ideation_add_item,
            commands::design_ideation_update_item,
            commands::design_ideation_delete_item,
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
