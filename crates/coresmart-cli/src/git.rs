//! Git side effects of an approved write: one file, no push.

use std::path::Path;
use std::process::Command;

use coresmart_core::{Error, Result};

/// Stage and commit exactly `relative`, leaving every other change alone.
pub fn commit_single_file(root: &Path, relative: &str, message: &str) -> Result<String> {
    run(root, "add", &["add", "--", relative])?;
    run(root, "commit", &["commit", "-m", message, "--", relative])?;
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|source| Error::GitCommand("rev-parse".to_string(), source.to_string()))?;
    if !output.status.success() {
        return Err(Error::GitCommand(
            "rev-parse".to_string(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run(root: &Path, stage: &str, args: &[&str]) -> Result<()> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|source| Error::GitCommand(stage.to_string(), source.to_string()))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(Error::GitCommand(
            stage.to_string(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ))
    }
}
