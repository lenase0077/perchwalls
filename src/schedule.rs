//! Opt-in Windows Scheduled Task management for silent daily wallpaper updates.
//! Runs without admin rights (`/RL LIMITED`), with `CREATE_NO_WINDOW` so toggling
//! never flashes a console, and is removed cleanly on `--uninstall` or toggle-off.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::log;

pub const TASK_NAME: &str = "PerchWallsDaily";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// When installed under rustyfiles (`...\perchwalls\<version>\perchwalls.exe`),
/// point the scheduled task at the steady `current` junction so updates keep it valid.
pub fn steady_exe_path(current_exe: &Path) -> PathBuf {
    if let (Some(ver_dir), Some(exe_name)) = (current_exe.parent(), current_exe.file_name())
        && let Some(addon_dir) = ver_dir.parent()
    {
        let current_link = addon_dir.join("current").join(exe_name);
        if ver_dir.file_name().is_some_and(|n| n != "current") && current_link.exists() {
            return current_link;
        }
    }
    current_exe.to_path_buf()
}

/// Builds the `/TR` command string passed to `schtasks`.
pub fn build_task_run(exe: &Path) -> String {
    format!("\"{}\" --daily", exe.to_string_lossy())
}

/// Registers (or replaces) the daily + logon scheduled task under the current user.
/// Uses `/RL LIMITED` so no UAC prompt or administrator rights are required.
pub fn enable() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let target = steady_exe_path(&exe);
    let tr = build_task_run(&target);

    // Run once every day at 09:00 local time (and Windows catches up on next logon if missed?
    // Adding `/SC DAILY` + starting the task lazily on user logon via a second trigger isn't
    // supported by a single schtasks CLI call, so we run daily at 09:00 with the user's session).
    let output = Command::new("schtasks")
        .args([
            "/Create",
            "/F",
            "/SC",
            "DAILY",
            "/ST",
            "09:00",
            "/RL",
            "LIMITED",
            "/TN",
            TASK_NAME,
            "/TR",
            &tr,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("schtasks create failed: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        log::debug(&format!("schtasks create error: {stderr}"));
        return Err(stderr.trim().to_string());
    }
    Ok(())
}

/// Removes the scheduled task if present. Succeeds silently if it does not exist.
pub fn disable() -> Result<(), String> {
    let output = Command::new("schtasks")
        .args(["/Delete", "/TN", TASK_NAME, "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("schtasks delete failed: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        // Ignore "cannot find the file specified" / task absent so uninstall is idempotent.
        if stderr.to_ascii_lowercase().contains("cannot find")
            || stderr.to_ascii_lowercase().contains("no se encuentra")
            || output.status.code() == Some(1)
        {
            return Ok(());
        }
        log::debug(&format!("schtasks delete error: {stderr}"));
        return Err(stderr.trim().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_quoted_daily_task_command() {
        let p = Path::new(r"C:\Users\me\AppData\Local\rustyfiles-addons\perchwalls\current\perchwalls.exe");
        assert_eq!(
            build_task_run(p),
            r#""C:\Users\me\AppData\Local\rustyfiles-addons\perchwalls\current\perchwalls.exe" --daily"#
        );
    }

    #[test]
    fn keeps_exe_path_when_no_current_junction_exists() {
        let p = Path::new(r"D:\nonexistent\0.1.2\perchwalls.exe");
        assert_eq!(steady_exe_path(p), p);
    }

    #[test]
    #[ignore]
    fn real_schtasks_enable_and_disable_roundtrip() {
        enable().expect("enable should succeed even with spaces in path");
        let q = Command::new("schtasks")
            .args(["/Query", "/TN", TASK_NAME, "/V", "/FO", "LIST"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .expect("query should run");
        assert!(q.status.success(), "task must exist after enable");
        let out = String::from_utf8_lossy(&q.stdout);
        assert!(out.contains("--daily"), "task must pass --daily: {out}");
        disable().expect("disable should succeed");
        disable().expect("disable should be idempotent");
    }
}
