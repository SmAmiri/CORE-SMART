//! CORE-SMART command line interface.

mod cli;
pub mod git;
pub mod workflow;

pub use cli::{
    folder_board_report, inspect, onboard_report, run, search_build_report, search_report,
    thinking_report, validate_pack, Cli, Command, Outcome, PackCommand,
};
