//! CORE-SMART command line interface.

mod cli;
pub mod git;
pub mod workflow;

pub use cli::{
    folder_board_report, index_rebuild_report, index_search_report, index_status_report, inspect,
    onboard_report, run, search_build_report, search_report, thinking_report, validate_pack, Cli,
    Command, IndexCommand, Outcome, PackCommand,
};
