//! CORE-SMART command line interface.

mod cli;
pub mod git;
pub mod workflow;

pub use cli::{inspect, run, validate_pack, Cli, Command, Outcome, PackCommand};
