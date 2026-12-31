use crate::db::Database;
use crate::models::{Game, ImportReport};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const SKIP_NAME_PATTERNS: &[&str] = &[
    "proton ",
    "steam linux runtime",
    "steamworks common redistributables",
    "steamvr",
    "soundtrack",
    "dedicated server",
];

const SKIP_APPIDS: &[&str] = &[
    "228980", "1070560", "1391110", "1628350", "1493710", "2180100", "2805730", "2348590",
    "1887720",
];

pub fn find_steam_roots() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let candidates = [
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.steam/steam"),
    ];
    let mut roots = Vec::new();
    let mut seen = HashSet::new();
    for p in candidates {
        if p.is_dir() {
            if let Ok(canon) = p.canonicalize() {
                if seen.insert(canon) {
                    roots.push(p);
                }
            }
        }
    }
    roots
}

fn extract_quoted_value(line: &str, key: &str) -> Option<String> {
    let trimmed = line.trim();
    let prefix = format!("\"{}\"", key);
    if !trimmed.to_ascii_lowercase().starts_with(&prefix.to_ascii_lowercase()) {
        return None;
    }
    let rest = trimmed[prefix.len()..].trim();
    let rest = rest.strip_prefix('"')?;
    let end = rest.rfind('"')?;
    Some(rest[..end].replace("\\\\", "/"))
}

fn parse_library_folders(vdf: &Path) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(vdf) else {
        return Vec::new();
    };
    let mut folders = Vec::new();
    for line in text.lines() {
        if let Some(val) = extract_quoted_value(line, "path") {
            let p = PathBuf::from(val);
            if p.is_dir() {
                folders.push(p);
            }
        }
    }
    folders
}

fn parse_acf(acf: &Path) -> (String, String) {
    let Ok(text) = fs::read_to_string(acf) else {
        return (String::new(), String::new());
    };
    let mut appid = String::new();
    let mut name = String::new();
    for line in text.lines() {
        if appid.is_empty() {
            if let Some(v) = extract_quoted_value(line, "appid") {
                appid = v;
            }
        }
        if name.is_empty() {
            if let Some(v) = extract_quoted_value(line, "name") {
                name = v;
            }
        }
        if !appid.is_empty() && !name.is_empty() {
            break;
        }
    }
    (appid, name)
}

fn find_steam_cover(steam_root: &Path, appid: &str) -> (String, String) {
    let cache = steam_root.join("appcache/librarycache");
    if !cache.is_dir() {
        return (String::new(), String::new());
    }
    let app_dir = cache.join(appid);
    let mut cover = String::new();
    let mut banner = String::new();

    let mut cover_candidates = vec![
        app_dir.join("library_600x900.jpg"),
        app_dir.join("library_capsule.jpg"),
        cache.join(format!("{}_library_600x900.jpg", appid)),
        app_dir.join("header.jpg"),
        cache.join(format!("{}_header.jpg", appid)),
        app_dir.join("icon.jpg"),
    ];
    let mut banner_candidates = vec![
        app_dir.join("library_hero.jpg"),
        cache.join(format!("{}_library_hero.jpg", appid)),
        app_dir.join("header.jpg"),
        cache.join(format!("{}_header.jpg", appid)),
    ];

    if app_dir.is_dir() {
        for entry in WalkDir::new(&app_dir).max_depth(3).into_iter().flatten() {
            if !entry.file_type().is_file() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy();
            if fname == "library_600x900.jpg" || fname == "library_capsule.jpg" {
                cover_candidates.insert(0, entry.path().to_path_buf());
            } else if fname == "library_hero.jpg" {
                banner_candidates.insert(0, entry.path().to_path_buf());
            }
        }
    }

    for c in cover_candidates {
        if c.is_file() {
            cover = c.to_string_lossy().to_string();
            break;
        }
    }
    for b in banner_candidates {
        if b.is_file() {
            banner = b.to_string_lossy().to_string();
            break;
        }
    }

    (cover, banner)
}

pub fn import_steam_games(db: &Database) -> ImportReport {
    import_steam_games_from(db, &find_steam_roots())
}

pub fn import_steam_games_from(db: &Database, roots: &[PathBuf]) -> ImportReport {
    if roots.is_empty() {
        return ImportReport {
            source: "steam".into(),
            found: 0,
            added: 0,
            message: "Steam: no se detectó ninguna librería instalada.".into(),
        };
    }

    let mut steamapps: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut seen_sa = HashSet::new();

    for root in roots {
        let main_sa = root.join("steamapps");
        if main_sa.is_dir() {
            let key = main_sa.canonicalize().unwrap_or_else(|_| main_sa.clone());
            if seen_sa.insert(key) {
                steamapps.push((root.clone(), main_sa.clone()));
            }
        }
        for lib in parse_library_folders(&main_sa.join("libraryfolders.vdf")) {
            let sa = lib.join("steamapps");
            if sa.is_dir() {
                let key = sa.canonicalize().unwrap_or_else(|_| sa.clone());
                if seen_sa.insert(key) {
                    steamapps.push((root.clone(), sa));
                }
            }
        }
    }

    let mut found = 0;
    let mut added = 0;
    let mut seen_appids = HashSet::new();

    for (root, sa_dir) in steamapps {
        let Ok(entries) = fs::read_dir(&sa_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let fname = entry.file_name().to_string_lossy().to_string();
            if !fname.starts_with("appmanifest_") || !fname.ends_with(".acf") {
                continue;
            }
            let (appid, name) = parse_acf(&path);
            if appid.is_empty()
                || name.is_empty()
                || SKIP_APPIDS.contains(&appid.as_str())
                || !seen_appids.insert(appid.clone())
            {
                continue;
            }
            let low = name.to_ascii_lowercase();
            if SKIP_NAME_PATTERNS.iter().any(|p| low.contains(p)) {
                continue;
            }

            let (cover, banner) = find_steam_cover(&root, &appid);
            found += 1;
            let game = Game {
                source: "steam".into(),
                source_id: appid.clone(),
                name,
                platform: "Steam".into(),
                family: "PC".into(),
                launch_uri: format!("steam://rungameid/{}", appid),
                cover_path: cover,
                banner_path: banner,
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
        source: "steam".into(),
        found,
        added,
        message: format!("Steam: {} juegos detectados ({} nuevos).", found, added),
    }
}
