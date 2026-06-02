use crate::error::{RcmError, Result};
use std::process::Command;
use std::thread;
use std::time::Duration;

/// Restart Windows Explorer.
///
/// `wait` is the delay between killing and restarting Explorer.
pub fn restart_explorer(wait: Duration) -> Result<()> {
    stop_explorer()?;
    thread::sleep(wait);
    start_explorer()
}

pub fn stop_explorer() -> Result<()> {
    let status = Command::new("taskkill")
        .args(["/f", "/im", "explorer.exe"])
        .status()
        .map_err(|error| RcmError::Process(format!("Failed to execute taskkill: {error}")))?;

    // Exit code 128 = process not found — harmless when Explorer isn't running.
    if status.success() || status.code() == Some(128) {
        Ok(())
    } else {
        Err(RcmError::Process(format!(
            "taskkill exited with code {:?}",
            status.code()
        )))
    }
}

pub fn start_explorer() -> Result<()> {
    Command::new("explorer.exe")
        .spawn()
        .map(|_| ())
        .map_err(|error| RcmError::Process(format!("Failed to start Explorer: {error}")))
}
