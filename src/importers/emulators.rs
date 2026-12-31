use crate::db::Database;
use crate::launcher::{installed_flatpak_ids, resolve_emulator_executable_with_flatpaks};
use crate::models::{EmulatorProfile, Game, ImportReport};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const COVER_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp"];

pub fn clean_rom_title(filename: &str) -> String {
    let mut stem = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename)
        .to_string();

    if stem.to_ascii_lowercase().ends_with(".xiso") {
        stem.truncate(stem.len() - 5);
    }

    // Strip parenthesized / bracketed region & revision tags like (USA), [Rev 1]
    let mut cleaned = String::with_capacity(stem.len());
    let mut depth_paren = 0usize;
    let mut depth_brack = 0usize;
    for ch in stem.chars() {
        match ch {
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '[' => depth_brack += 1,
            ']' => depth_brack = depth_brack.saturating_sub(1),
            _ if depth_paren == 0 && depth_brack == 0 => cleaned.push(ch),
            _ => {}
        }
    }

    let cleaned = cleaned.replace('_', " ");
    let collapsed: Vec<&str> = cleaned.split_whitespace().collect();
    let res = collapsed.join(" ").trim_matches(|c| c == '-' || c == ' ').to_string();
    if res.is_empty() {
        stem
    } else {
        res
    }
}

fn find_local_rom_cover(rom_path: &Path) -> String {
    let Some(stem) = rom_path.file_stem().and_then(|s| s.to_str()) else {
        return String::new();
    };
    let Some(parent) = rom_path.parent() else {
        return String::new();
    };

    for ext in COVER_EXTS {
        let direct = parent.join(format!("{}.{}", stem, ext));
        if direct.is_file() {
            return direct.to_string_lossy().to_string();
        }
        for sub in ["covers", "boxart", "images", "media", "artwork"] {
            let p = parent.join(sub).join(format!("{}.{}", stem, ext));
            if p.is_file() {
                return p.to_string_lossy().to_string();
            }
        }
    }
    String::new()
}

pub fn detect_emulator_statuses(db: &Database) -> Vec<EmulatorProfile> {
    let flatpaks = installed_flatpak_ids();
    let mut list = db.list_emulators().unwrap_or_default();
    for emu in &mut list {
        if let Some(cmd) = resolve_emulator_executable_with_flatpaks(emu, &flatpaks) {
            emu.installed = true;
            emu.resolved_command = cmd.join(" ");
        } else {
            emu.installed = false;
            emu.resolved_command.clear();
        }
    }
    // Always float installed/detected emulators to the very top so they are immediately visible!
    list.sort_by(|a, b| {
        b.installed
            .cmp(&a.installed)
            .then_with(|| a.family.cmp(&b.family))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(raw)
}

/// Auto-discovers ROM folders already configured inside native/Flatpak emulator config files
/// (PCSX2, Rosalie's Mupen GUI / RMG, Dolphin, DuckStation) so games appear in Gdisks automatically!
pub fn discover_emulator_config_rom_dirs(emulator_id: &str) -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut seen = HashSet::new();

    let mut push_dir = |raw: &str| {
        let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
        if trimmed.is_empty() {
            return;
        }
        let p = expand_tilde(trimmed);
        if p.is_dir() {
            let key = p.canonicalize().unwrap_or_else(|_| p.clone());
            if seen.insert(key) {
                found.push(p);
            }
        }
    };

    let ini_files: Vec<PathBuf> = match emulator_id {
        "pcsx2" => vec![
            home.join(".var/app/net.pcsx2.PCSX2/config/PCSX2/inis/PCSX2.ini"),
            home.join(".config/PCSX2/inis/PCSX2.ini"),
        ],
        "rmg" => vec![
            home.join(".var/app/com.github.Rosalie241.RMG/config/RMG/mupen64plus.cfg"),
            home.join(".config/RMG/mupen64plus.cfg"),
        ],
        "duckstation" => vec![
            home.join(".var/app/org.duckstation.DuckStation/config/duckstation/settings.ini"),
            home.join(".config/duckstation/settings.ini"),
            home.join(".local/share/duckstation/settings.ini"),
        ],
        "dolphin" => vec![
            home.join(".var/app/org.DolphinEmu.dolphin-emu/config/dolphin-emu/Dolphin.ini"),
            home.join(".config/dolphin-emu/Dolphin.ini"),
        ],
        _ => vec![],
    };

    for cfg in ini_files {
        let Ok(text) = fs::read_to_string(&cfg) else {
            continue;
        };
        let mut section = String::new();
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with('[') && t.ends_with(']') {
                section = t[1..t.len() - 1].to_ascii_lowercase();
                continue;
            }
            if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
                continue;
            }
            let Some((k, v)) = t.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match emulator_id {
                "pcsx2" | "duckstation" => {
                    if section == "gamelist" && (key == "paths" || key == "recursivepaths") {
                        push_dir(val);
                    }
                }
                "rmg" => {
                    if (section.contains("rombrowser") || section.contains("rmg") || section.contains("rosalie"))
                        && (key == "directory" || key == "rombrowserdirectory")
                    {
                        push_dir(val);
                    }
                }
                "dolphin" => {
                    if section == "general" && key.starts_with("isopath") {
                        push_dir(val);
                    }
                }
                _ => {}
            }
        }
    }

    found
}

pub fn scan_emulator_roms(db: &Database, emulator_id: &str) -> ImportReport {
    let Some(emu) = db.get_emulator(emulator_id).ok().flatten() else {
        return ImportReport {
            source: "emulator".into(),
            found: 0,
            added: 0,
            message: "Perfil de emulador no encontrado.".into(),
        };
    };

    let exts: HashSet<String> = emu
        .extensions
        .iter()
        .map(|e| {
            let low = e.trim().to_ascii_lowercase();
            if low.starts_with('.') {
                low
            } else {
                format!(".{}", low)
            }
        })
        .collect();

    let mut dirs_to_scan: Vec<PathBuf> = emu
        .rom_dirs
        .iter()
        .map(|p| expand_tilde(p.trim()))
        .collect();
    // Also merge any ROM directories already configured inside PCSX2 / RMG / Dolphin / DuckStation!
    for auto_dir in discover_emulator_config_rom_dirs(&emu.id) {
        if !dirs_to_scan.iter().any(|d| d == &auto_dir) {
            dirs_to_scan.push(auto_dir);
        }
    }

    let mut found = 0;
    let mut added = 0;

    for dir in dirs_to_scan {
        if !dir.is_dir() {
            continue;
        }

        let files: Vec<PathBuf> = WalkDir::new(&dir)
            .follow_links(true)
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path())
            .collect();

        // If a folder contains .cue or .m3u, ignore raw .bin track files in that same folder
        let cue_dirs: HashSet<PathBuf> = files
            .iter()
            .filter(|f| {
                matches!(
                    f.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
                    Some("cue") | Some("m3u")
                )
            })
            .filter_map(|f| f.parent().map(|p| p.to_path_buf()))
            .collect();

        for f in files {
            let ext = f
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| format!(".{}", s.to_ascii_lowercase()))
                .unwrap_or_default();

            if !exts.is_empty() && !exts.contains(&ext) {
                continue;
            }
            if ext == ".bin" {
                if let Some(parent) = f.parent() {
                    if cue_dirs.contains(parent) {
                        continue;
                    }
                }
            }

            let abs = f.canonicalize().unwrap_or_else(|_| f.clone());
            let fname = abs
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("ROM");
            let title = clean_rom_title(fname);
            let cover = find_local_rom_cover(&abs);

            found += 1;
            let game = Game {
                source: "emulator".into(),
                source_id: format!("{}:{}", emu.id, abs.to_string_lossy()),
                name: title,
                platform: emu.platform.clone(),
                family: emu.family.clone(),
                rom_path: abs.to_string_lossy().to_string(),
                emulator_id: emu.id.clone(),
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
        source: "emulator".into(),
        found,
        added,
        message: format!("{}: {} ROMs detectadas ({} nuevas).", emu.name, found, added),
    }
}

pub fn scan_all_emulators(db: &Database) -> ImportReport {
    let mut total_found = 0;
    let mut total_added = 0;
    for emu in db.list_emulators().unwrap_or_default() {
        let has_auto = !discover_emulator_config_rom_dirs(&emu.id).is_empty();
        if emu.rom_dirs.is_empty() && !has_auto {
            continue;
        }
        let r = scan_emulator_roms(db, &emu.id);
        total_found += r.found;
        total_added += r.added;
    }
    ImportReport {
        source: "emulator".into(),
        found: total_found,
        added: total_added,
        message: format!(
            "Emuladores: {} ROMs escaneadas ({} nuevas).",
            total_found, total_added
        ),
    }
}
