use crate::db::Database;
use crate::models::{Game, ImportReport};
use rusqlite::{Connection, OpenFlags};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub fn find_lutris_dbs() -> Vec<(PathBuf, PathBuf)> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let candidates = [
        (
            home.join(".local/share/lutris/pga.db"),
            home.join(".cache/lutris"),
        ),
        (
            home.join(".var/app/net.lutris.Lutris/data/lutris/pga.db"),
            home.join(".var/app/net.lutris.Lutris/cache/lutris"),
        ),
    ];
    candidates
        .into_iter()
        .filter(|(db, _)| db.is_file())
        .collect()
}

fn find_lutris_art(slug: &str, cache_root: &Path, data_root: &Path) -> (String, String) {
    if slug.is_empty() {
        return (String::new(), String::new());
    }
    let mut cover = String::new();
    let mut banner = String::new();

    for dir in [cache_root.join("coverart"), data_root.join("coverart")] {
        for ext in ["jpg", "png", "webp", "jpeg"] {
            let p = dir.join(format!("{}.{}", slug, ext));
            if p.is_file() {
                cover = p.to_string_lossy().to_string();
                break;
            }
        }
        if !cover.is_empty() {
            break;
        }
    }

    for dir in [cache_root.join("banners"), data_root.join("banners")] {
        for ext in ["jpg", "png", "webp", "jpeg"] {
            let p = dir.join(format!("{}.{}", slug, ext));
            if p.is_file() {
                banner = p.to_string_lossy().to_string();
                break;
            }
        }
        if !banner.is_empty() {
            break;
        }
    }

    if cover.is_empty() {
        cover = banner.clone();
    }
    (cover, banner)
}

pub fn import_lutris_games(db: &Database) -> ImportReport {
    import_lutris_games_from(db, &find_lutris_dbs())
}

pub fn import_lutris_games_from(db: &Database, targets: &[(PathBuf, PathBuf)]) -> ImportReport {
    if targets.is_empty() {
        return ImportReport {
            source: "lutris".into(),
            found: 0,
            added: 0,
            message: "Lutris: no se encontró base de datos (pga.db).".into(),
        };
    }

    let mut found = 0;
    let mut added = 0;

    for (pga_path, cache_root) in targets {
        let Ok(conn) = Connection::open_with_flags(
            pga_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ) else {
            continue;
        };

        let mut cols = HashSet::new();
        if let Ok(mut st) = conn.prepare("PRAGMA table_info(games)") {
            if let Ok(rows) = st.query_map([], |r| r.get::<_, String>(1)) {
                for c in rows.flatten() {
                    cols.insert(c);
                }
            }
        }
        if !cols.contains("id") || !cols.contains("name") {
            continue;
        }

        let has_installed = cols.contains("installed");
        let has_slug = cols.contains("slug");
        let has_runner = cols.contains("runner");
        let has_platform = cols.contains("platform");
        let has_hidden = cols.contains("hidden");

        let sql = format!(
            "SELECT id, name, {}, {}, {}, {} FROM games {}",
            if has_slug { "COALESCE(slug, '')" } else { "''" },
            if has_runner { "COALESCE(runner, '')" } else { "''" },
            if has_platform { "COALESCE(platform, '')" } else { "''" },
            if has_hidden { "COALESCE(hidden, 0)" } else { "0" },
            if has_installed { "WHERE installed = 1" } else { "" }
        );

        let Ok(mut stmt) = conn.prepare(&sql) else {
            continue;
        };
        let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?,
            ))
        }) else {
            continue;
        };

        let data_root = pga_path.parent().unwrap_or_else(|| Path::new("."));
        for item in rows.flatten() {
            let (id, name, slug, runner, platform, hidden) = item;
            if hidden != 0 || name.trim().is_empty() {
                continue;
            }
            let plat_label = if !platform.trim().is_empty() {
                platform.trim().to_string()
            } else if !runner.trim().is_empty() {
                format!("Lutris ({})", runner.trim())
            } else {
                "Lutris".to_string()
            };
            let (cover, banner) = find_lutris_art(slug.trim(), cache_root, data_root);
            found += 1;
            let game = Game {
                source: "lutris".into(),
                source_id: id.to_string(),
                name: name.trim().to_string(),
                platform: plat_label,
                family: "PC".into(),
                launch_uri: format!("lutris:rungameid/{}", id),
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
        source: "lutris".into(),
        found,
        added,
        message: format!("Lutris: {} juegos detectados ({} nuevos).", found, added),
    }
}
