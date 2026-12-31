//! Crash-proof, non-blocking native Linux file/folder pickers using KDE `kdialog` with `zenity` fallback.

use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone)]
pub enum DialogTarget {
    AddRomDir(String),
    GameLocalCover(String),
    ManualExecutable,
    ManualWorkdir,
    ManualRom,
    ManualCover,
    EditGameExecutable,
    EditEmulatorExecutable,
}

#[derive(Debug, Clone, Copy)]
pub enum DialogKind {
    Folder,
    AnyFile,
    ImageFile,
}

fn default_start_dir() -> String {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "/".to_string())
}

/// Runs a native desktop picker in a separate OS process (call from a background thread!).
/// Never blocks the Wayland/OpenGL render loop and never panics the launcher.
pub fn run_native_picker(title: &str, kind: DialogKind) -> Option<PathBuf> {
    let start = default_start_dir();

    // 1. Prefer KDE Plasma native `kdialog`
    if which::which("kdialog").is_ok() {
        let mut cmd = Command::new("kdialog");
        cmd.args(["--title", title]);
        match kind {
            DialogKind::Folder => {
                cmd.args(["--getexistingdirectory", &start]);
            }
            DialogKind::AnyFile => {
                cmd.args(["--getopenfilename", &start]);
            }
            DialogKind::ImageFile => {
                cmd.args([
                    "--getopenfilename",
                    &start,
                    "Imágenes (*.png *.jpg *.jpeg *.webp)",
                ]);
            }
        }
        if let Ok(out) = cmd.output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
            // User cancelled cleanly (exit code 1)
            if out.status.code() == Some(1) {
                return None;
            }
        }
    }

    // 2. Fallback to `zenity`
    if which::which("zenity").is_ok() {
        let mut cmd = Command::new("zenity");
        cmd.arg("--file-selection");
        cmd.arg(format!("--title={}", title));
        match kind {
            DialogKind::Folder => {
                cmd.arg("--directory");
            }
            DialogKind::AnyFile => {}
            DialogKind::ImageFile => {
                cmd.arg("--file-filter=Imágenes | *.png *.jpg *.jpeg *.webp");
            }
        }
        if let Ok(out) = cmd.output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
    }

    None
}
