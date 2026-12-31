use crate::db::Database;
use crate::models::{Game, ImportReport};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
const SKIP_DESKTOP_STEMS: &[&str] = &[
    "steam",
    "lutris",
    "gdisks",
    "heroic",
    "cartridges",
    "retroarch",
    "dolphin-emu",
    "pcsx2",
    "pcsx2-qt",
    "duckstation",
    "duckstation-qt",
    "rpcs3",
    "ppsspp",
    "xemu",
    "cemu",
    "flycast",
    "melonds",
    "mgba",
    "ryujinx",
    "azahar",
];

pub fn import_heroic_games(db: &Database) -> ImportReport {
    let Some(home) = dirs::home_dir() else {
        return ImportReport {
            source: "heroic".into(),
            found: 0,
            added: 0,
            message: "Heroic: sin directorio HOME.".into(),
        };
    };
    let roots = [
        home.join(".config/heroic"),
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"),
    ];

    let mut found = 0;
    let mut added = 0;

    for root in roots {
        if !root.is_dir() {
            continue;
        }

        // Legendary (Epic)
        let leg = root.join("legendaryConfig/legendary/installed.json");
        if let Ok(text) = fs::read_to_string(&leg) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(map) = val.as_object() {
                    for (app_name, item) in map {
                        let title = item
                            .get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or(app_name)
                            .trim()
                            .to_string();
                        found += 1;
                        let game = Game {
                            source: "heroic".into(),
                            source_id: format!("legendary:{}", app_name),
                            name: title,
                            platform: "Heroic (Epic)".into(),
                            family: "PC".into(),
                            launch_uri: format!("heroic://launch/legendary/{}", app_name),
                            ..Game::default()
                        };
                        if let Ok((_, created)) = db.upsert_imported_game(&game) {
                            if created {
                                added += 1;
                            }
                        }
                    }
                }
            }
        }

        // GOG
        let gog = root.join("gog_store/installed.json");
        if let Ok(text) = fs::read_to_string(&gog) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(arr) = val.get("installed").and_then(|v| v.as_array()) {
                    for item in arr {
                        let Some(app_id) = item.get("appName").and_then(|v| v.as_str()) else {
                            continue;
                        };
                        let title = item
                            .get("title")
                            .and_then(|v| v.as_str())
                            .or_else(|| {
                                item.get("install_path")
                                    .and_then(|v| v.as_str())
                                    .and_then(|p| Path::new(p).file_name())
                                    .and_then(|n| n.to_str())
                            })
                            .unwrap_or(app_id)
                            .trim()
                            .to_string();
                        found += 1;
                        let game = Game {
                            source: "heroic".into(),
                            source_id: format!("gog:{}", app_id),
                            name: title,
                            platform: "Heroic (GOG)".into(),
                            family: "PC".into(),
                            launch_uri: format!("heroic://launch/gog/{}", app_id),
                            ..Game::default()
                        };
                        if let Ok((_, created)) = db.upsert_imported_game(&game) {
                            if created {
                                added += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    ImportReport {
        source: "heroic".into(),
        found,
        added,
        message: format!("Heroic: {} juegos detectados ({} nuevos).", found, added),
    }
}

#[allow(dead_code)]
fn strip_field_codes(exec: &str) -> String {
    let mut out = Vec::new();
    for tok in exec.split_whitespace() {
        if tok.len() == 2 && tok.starts_with('%') {
            continue;
        }
        out.push(tok);
    }
    out.join(" ")
}

#[allow(dead_code)]
pub fn import_desktop_games(db: &Database) -> ImportReport {
    let home = dirs::home_dir().unwrap_or_default();
    let dirs_to_scan = [
        home.join(".local/share/applications"),
        PathBuf::from("/usr/share/applications"),
        home.join(".local/share/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];
    import_desktop_games_from(db, &dirs_to_scan)
}

#[allow(dead_code)]
pub fn import_desktop_games_from(db: &Database, dirs_to_scan: &[PathBuf]) -> ImportReport {
    let mut found = 0;
    let mut added = 0;
    let mut seen = HashSet::new();

    for dir in dirs_to_scan {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if stem.is_empty()
                || !seen.insert(stem.clone())
                || SKIP_DESKTOP_STEMS
                    .iter()
                    .any(|s| stem == *s || stem.ends_with(&format!(".{}", s)))
            {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let mut in_entry = false;
            let mut name = String::new();
            let mut exec_cmd = String::new();
            let mut workdir = String::new();
            let mut icon = String::new();
            let mut categories = String::new();
            let mut no_display = false;

            for line in text.lines() {
                let t = line.trim();
                if t.starts_with('[') {
                    in_entry = t == "[Desktop Entry]";
                    continue;
                }
                if !in_entry || t.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = t.split_once('=') {
                    match k.trim() {
                        "Name" if name.is_empty() => name = v.trim().to_string(),
                        "Exec" if exec_cmd.is_empty() => exec_cmd = strip_field_codes(v.trim()),
                        "Path" if workdir.is_empty() => workdir = v.trim().to_string(),
                        "Icon" if icon.is_empty() => icon = v.trim().to_string(),
                        "Categories" => categories = v.trim().to_string(),
                        "NoDisplay" => no_display = v.trim().eq_ignore_ascii_case("true"),
                        _ => {}
                    }
                }
            }

            if no_display || name.is_empty() || exec_cmd.is_empty() {
                continue;
            }
            let is_game = categories
                .split(';')
                .any(|c| c.trim().eq_ignore_ascii_case("game"));
            if !is_game {
                continue;
            }
            let low_exec = exec_cmd.to_ascii_lowercase();
            if low_exec.contains("steam://rungameid") || low_exec.contains("lutris:rungameid") {
                continue;
            }

            let cover = if !icon.is_empty() && Path::new(&icon).is_file() {
                icon
            } else {
                String::new()
            };
            let fname = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&stem)
                .to_string();

            found += 1;
            let game = Game {
                source: "desktop".into(),
                source_id: fname,
                name,
                platform: "Linux / App".into(),
                family: "PC".into(),
                executable: exec_cmd,
                workdir,
                cover_path: cover,
                ..Game::default()
            };
            if let Ok((_, created)) = db.upsert_imported_game(&game) {
                if created {
                    added += 1;
                }
            }
        }
    }

    ImportReport {
        source: "desktop".into(),
        found,
        added,
        message: format!(
            "Apps Linux (.desktop): {} juegos detectados ({} nuevos).",
            found, added
        ),
    }
}
