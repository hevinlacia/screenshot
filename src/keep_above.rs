//! Keep-above (always-on-top) support for the pin window.
//!
//! Two backends are used depending on the session:
//! - **X11**: winit's [`egui::ViewportCommand::WindowLevel`] works via
//!   `_NET_WM_STATE_ABOVE`, so the UI layer only needs the egui command.
//! - **KDE Wayland**: winit's window level is a no-op on Wayland, so the
//!   compositor never pins the window. We drive KWin's `keepAbove` window
//!   property through KWin's scripting DBus interface instead.

use std::process::Command;

use anyhow::{Context, Result};

/// KWin DBus service and the scripting object used by the bridge.
const KWIN_SERVICE: &str = "org.kde.KWin";
const KWIN_SCRIPTING_OBJECT: &str = "/Scripting";
const KWIN_SCRIPTING_IFACE: &str = "org.kde.kwin.Scripting";
/// Fixed plugin name so repeated loads replace the previous instance.
const PLUGIN_NAME: &str = "pinshot-keep-above";
/// Temporary script path handed to KWin's script loader.
const SCRIPT_PATH: &str = "/tmp/pinshot-keep-above.js";
/// Caption prefix matched by the script (e.g. "Pinshot Pin", "Pinshot Pin2").
const WINDOW_CAPTION: &str = "Pinshot Pin";

/// Returns `true` when the current session is a Wayland session.
pub fn is_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var("XDG_SESSION_TYPE")
            .map(|session| session == "wayland")
            .unwrap_or(false)
}

/// Builds the KWin scripting snippet that sets `keepAbove` on every Pinshot
/// pin window. Kept as a pure function so it is easy to unit-test.
fn kwin_script(keep_above: bool) -> String {
    let flag = if keep_above { "true" } else { "false" };
    format!(
        "const windows = workspace.windowList();\n\
         for (const w of windows) {{\n\
         \x20   if (w.caption && w.caption.startsWith(\"{WINDOW_CAPTION}\")) {{\n\
         \x20       w.keepAbove = {flag};\n\
         \x20   }}\n\
         }}\n"
    )
}

/// Sets keep-above for all Pinshot pin windows through KWin scripting.
///
/// Returns `Ok(())` when the DBus bridge ran without errors, even if no
/// window matched at the moment of the call (windows come and go).
pub fn kwin_set_keep_above(keep_above: bool) -> Result<()> {
    std::fs::write(SCRIPT_PATH, kwin_script(keep_above))
        .with_context(|| format!("failed to write kwin script {SCRIPT_PATH}"))?;

    // Unload any previous instance so loadScript registers a fresh one.
    let _ = qdbus6(
        format!("{KWIN_SCRIPTING_IFACE}.unloadScript"),
        &[PLUGIN_NAME],
    );

    qdbus6(
        format!("{KWIN_SCRIPTING_IFACE}.loadScript"),
        &[SCRIPT_PATH, PLUGIN_NAME],
    )?;
    qdbus6(format!("{KWIN_SCRIPTING_IFACE}.start"), &[])?;
    // The script has already run by now; drop it so it does not linger.
    let _ = qdbus6(
        format!("{KWIN_SCRIPTING_IFACE}.unloadScript"),
        &[PLUGIN_NAME],
    );
    Ok(())
}

/// Runs `qdbus6 <service> <object> <method> [args...]` and returns stdout.
fn qdbus6(method: String, args: &[&str]) -> Result<String> {
    let output = Command::new("qdbus6")
        .arg(KWIN_SERVICE)
        .arg(KWIN_SCRIPTING_OBJECT)
        .arg(method)
        .args(args)
        .output()
        .with_context(|| "failed to run qdbus6 (is KWin/qdbus6 installed?)")?;
    anyhow::ensure!(
        output.status.success(),
        "qdbus6 call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_sets_keep_above_true() {
        let script = kwin_script(true);
        assert!(script.contains("w.keepAbove = true;"), "{script}");
        assert!(
            script.contains(r#"w.caption.startsWith("Pinshot Pin")"#),
            "{script}"
        );
        assert!(script.contains("workspace.windowList()"), "{script}");
    }

    #[test]
    fn script_sets_keep_above_false() {
        let script = kwin_script(false);
        assert!(script.contains("w.keepAbove = false;"), "{script}");
    }

    #[test]
    fn wayland_detection_prefers_wayland_display() {
        // Safety: test-only env mutation on a single-threaded test.
        unsafe { std::env::set_var("WAYLAND_DISPLAY", "wayland-0") };
        assert!(is_wayland());
    }

    #[test]
    fn non_wayland_session_reports_false() {
        // Safety: test-only env mutation on a single-threaded test.
        unsafe {
            std::env::remove_var("WAYLAND_DISPLAY");
            std::env::set_var("XDG_SESSION_TYPE", "x11");
        }
        assert!(!is_wayland());
    }
}
