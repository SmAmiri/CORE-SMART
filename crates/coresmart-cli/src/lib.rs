//! CORE-SMART command line interface.

mod cli;
pub mod git;
pub mod workflow;

pub use cli::{
    board_report, folder_board_report, inspect, inspect_in, onboard_report, onboard_report_in, run,
    search_build_report, search_report, thinking_report, validate_pack, BoardProfileCommand, Cli,
    Command, Outcome, PackCommand,
};
