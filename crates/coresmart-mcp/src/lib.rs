//! Loopback MCP server for CORE-SMART (M5.3, ADR-0017).
//!
//! Only read-only tools are exposed in this milestone. A random token is
//! generated per process, kept in memory and printed once at startup. The
//! server binds to the loopback interface and never writes to a workspace.

pub mod protocol;
pub mod tools;
mod transport;

pub use transport::{AuthToken, Server};
