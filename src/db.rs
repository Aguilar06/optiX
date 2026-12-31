use crate::config::{db_path, default_emulators};
use crate::models::{EmulatorProfile, Game, Settings};
use rusqlite::{params, Connection, OptionalExtension, Result};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone)]
pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn open_default() -> Result<Self> {
        Self::open(db_path())
    }

    pub fn open(path: PathBuf) -> Result<Self> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let db = Self { path };
        db.init_schema()?;
        db.seed_defaults()?;
        Ok(db)
    }

    fn conn(&self) -> Result<Connection> {
        Connection::open(&self.path)
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn()?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS games (
                id TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                source_id TEXT DEFAULT '',
                name TEXT NOT NULL,
                platform TEXT DEFAULT 'PC',
                family TEXT DEFAULT 'PC',
                executable TEXT DEFAULT '',
                args TEXT DEFAULT '',
                workdir TEXT DEFAULT '',
                env_json TEXT DEFAULT '{}',
                launch_uri TEXT DEFAULT '',
                rom_path TEXT DEFAULT '',
                emulator_id TEXT DEFAULT '',
                cover_path TEXT DEFAULT '',
                banner_path TEXT DEFAULT '',
                favorite INTEGER DEFAULT 0,
                hidden INTEGER DEFAULT 0,
                removed INTEGER DEFAULT 0,
                play_count INTEGER DEFAULT 0,
                play_time_sec INTEGER DEFAULT 0,
                last_played INTEGER DEFAULT 0,
                added_at INTEGER DEFAULT 0,
                notes TEXT DEFAULT ''
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_games_source_key
                ON games(source, source_id)
                WHERE source_id != '';

            CREATE TABLE IF NOT EXISTS emulators (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                platform TEXT NOT NULL,
                family TEXT NOT NULL,
                executable TEXT NOT NULL,
                alt_executables_json TEXT DEFAULT '[]',
                args_template TEXT DEFAULT '\"{rom}\"',
                extensions_json TEXT DEFAULT '[]',
                rom_dirs_json TEXT DEFAULT '[]',
                accent TEXT DEFAULT '#a855f7',
                is_custom INTEGER DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    fn seed_defaults(&self) -> Result<()> {
        let conn = self.conn()?;
        for emu in default_emulators() {
            conn.execute(
                "INSERT OR IGNORE INTO emulators (
                    id, name, platform, family, executable,
                    alt_executables_json, args_template, extensions_json,
                    rom_dirs_json, accent, is_custom
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0)",
                params![
                    emu.id,
                    emu.name,
                    emu.platform,
                    emu.family,
                    emu.executable,
                    serde_json::to_string(&emu.alt_executables).unwrap_or_else(|_| "[]".into()),
                    emu.args_template,
                    serde_json::to_string(&emu.extensions).unwrap_or_else(|_| "[]".into()),
                    serde_json::to_string(&emu.rom_dirs).unwrap_or_else(|_| "[]".into()),
                    emu.accent,
                ],
            )?;
        }
        Ok(())
    }

    // ── Settings ─────────────────────────────────────────────────────────

    pub fn load_settings(&self) -> Settings {
        let Ok(conn) = self.conn() else {
            return Settings::default();
        };
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM settings WHERE key = 'app_settings'",
                [],
                |r| r.get(0),
            )
            .optional()
            .unwrap_or(None);
        raw.and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        let conn = self.conn()?;
        let json = serde_json::to_string(settings).unwrap_or_else(|_| "{}".into());
        conn.execute(
            "INSERT INTO settings (key, value_json) VALUES ('app_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![json],
        )?;
        Ok(())
    }

    // ── Games ────────────────────────────────────────────────────────────

    fn row_to_game(row: &rusqlite::Row<'_>) -> Result<Game> {
        let env_str: String = row.get("env_json")?;
        let env: HashMap<String, String> = serde_json::from_str(&env_str).unwrap_or_default();
        Ok(Game {
            id: row.get("id")?,
            source: row.get("source")?,
            source_id: row.get("source_id")?,
            name: row.get("name")?,
            platform: row.get("platform")?,
            family: row.get("family")?,
            executable: row.get("executable")?,
            args: row.get("args")?,
            workdir: row.get("workdir")?,
            env,
            launch_uri: row.get("launch_uri")?,
            rom_path: row.get("rom_path")?,
            emulator_id: row.get("emulator_id")?,
            cover_path: row.get("cover_path")?,
            banner_path: row.get("banner_path")?,
            favorite: row.get::<_, i64>("favorite")? != 0,
            hidden: row.get::<_, i64>("hidden")? != 0,
            removed: row.get::<_, i64>("removed")? != 0,
            play_count: row.get::<_, i64>("play_count")?.max(0) as u32,
            play_time_sec: row.get::<_, i64>("play_time_sec")?.max(0) as u64,
            last_played: row.get("last_played")?,
            added_at: row.get("added_at")?,
            notes: row.get("notes")?,
        })
    }

    pub fn list_games(&self, include_hidden: bool) -> Result<Vec<Game>> {
        let conn = self.conn()?;
        let sql = if include_hidden {
            "SELECT * FROM games WHERE removed = 0
             ORDER BY favorite DESC, last_played DESC, lower(name) ASC"
        } else {
            "SELECT * FROM games WHERE removed = 0 AND hidden = 0
             ORDER BY favorite DESC, last_played DESC, lower(name) ASC"
        };
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map([], Self::row_to_game)?;
        let mut out = Vec::new();
        for g in rows.flatten() {
            out.push(g);
        }
        Ok(out)
    }

    #[allow(dead_code)]
    pub fn get_game(&self, id: &str) -> Result<Option<Game>> {
        let conn = self.conn()?;
        conn.query_row("SELECT * FROM games WHERE id = ?1", params![id], Self::row_to_game)
            .optional()
    }

    /// Upsert an imported game keyed by (source, source_id), preserving user customizations.
    /// Returns (game_id, created_new).
    pub fn upsert_imported_game(&self, game: &Game) -> Result<(String, bool)> {
        let conn = self.conn()?;
        if !game.source_id.is_empty() {
            let existing: Option<(String, i64, String, String)> = conn
                .query_row(
                    "SELECT id, removed, cover_path, banner_path FROM games WHERE source = ?1 AND source_id = ?2",
                    params![game.source, game.source_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;

            if let Some((eid, removed, old_cover, old_banner)) = existing {
                if removed != 0 {
                    return Ok((eid, false));
                }
                let cover = if !old_cover.is_empty() {
                    old_cover
                } else {
                    game.cover_path.clone()
                };
                let banner = if !old_banner.is_empty() {
                    old_banner
                } else {
                    game.banner_path.clone()
                };
                conn.execute(
                    "UPDATE games SET
                        name = ?1, platform = ?2, family = ?3,
                        executable = ?4, args = ?5, workdir = ?6,
                        launch_uri = ?7, rom_path = ?8, emulator_id = ?9,
                        cover_path = ?10, banner_path = ?11
                     WHERE id = ?12",
                    params![
                        game.name,
                        game.platform,
                        game.family,
                        game.executable,
                        game.args,
                        game.workdir,
                        game.launch_uri,
                        game.rom_path,
                        game.emulator_id,
                        cover,
                        banner,
                        eid,
                    ],
                )?;
                return Ok((eid, false));
            }
        }

        let id = if game.id.is_empty() {
            Uuid::new_v4().to_string()
        } else {
            game.id.clone()
        };
        let env_json = serde_json::to_string(&game.env).unwrap_or_else(|_| "{}".into());
        conn.execute(
            "INSERT INTO games (
                id, source, source_id, name, platform, family,
                executable, args, workdir, env_json, launch_uri,
                rom_path, emulator_id, cover_path, banner_path,
                favorite, hidden, removed, play_count, play_time_sec,
                last_played, added_at, notes
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6,
                ?7, ?8, ?9, ?10, ?11,
                ?12, ?13, ?14, ?15,
                ?16, ?17, 0, 0, 0,
                0, ?18, ?19
            )",
            params![
                id,
                game.source,
                game.source_id,
                game.name,
                game.platform,
                game.family,
                game.executable,
                game.args,
                game.workdir,
                env_json,
                game.launch_uri,
                game.rom_path,
                game.emulator_id,
                game.cover_path,
                game.banner_path,
                if game.favorite { 1 } else { 0 },
                if game.hidden { 1 } else { 0 },
                now_ts(),
                game.notes,
            ],
        )?;
        Ok((id, true))
    }

    pub fn save_game(&self, game: &Game) -> Result<String> {
        let conn = self.conn()?;
        let id = if game.id.is_empty() {
            Uuid::new_v4().to_string()
        } else {
            game.id.clone()
        };
        let env_json = serde_json::to_string(&game.env).unwrap_or_else(|_| "{}".into());
        let exists: bool = conn
            .query_row("SELECT 1 FROM games WHERE id = ?1", params![id], |_| Ok(true))
            .optional()?
            .unwrap_or(false);

        if exists {
            conn.execute(
                "UPDATE games SET
                    source = ?1, name = ?2, platform = ?3, family = ?4,
                    executable = ?5, args = ?6, workdir = ?7, env_json = ?8,
                    launch_uri = ?9, rom_path = ?10, emulator_id = ?11,
                    cover_path = ?12, banner_path = ?13, favorite = ?14,
                    hidden = ?15, notes = ?16
                 WHERE id = ?17",
                params![
                    game.source,
                    game.name,
                    game.platform,
                    game.family,
                    game.executable,
                    game.args,
                    game.workdir,
                    env_json,
                    game.launch_uri,
                    game.rom_path,
                    game.emulator_id,
                    game.cover_path,
                    game.banner_path,
                    if game.favorite { 1 } else { 0 },
                    if game.hidden { 1 } else { 0 },
                    game.notes,
                    id,
                ],
            )?;
        } else {
            conn.execute(
                "INSERT INTO games (
                    id, source, source_id, name, platform, family,
                    executable, args, workdir, env_json, launch_uri,
                    rom_path, emulator_id, cover_path, banner_path,
                    favorite, hidden, removed, play_count, play_time_sec,
                    last_played, added_at, notes
                ) VALUES (
                    ?1, ?2, '', ?3, ?4, ?5,
                    ?6, ?7, ?8, ?9, ?10,
                    ?11, ?12, ?13, ?14,
                    ?15, ?16, 0, 0, 0,
                    0, ?17, ?18
                )",
                params![
                    id,
                    game.source,
                    game.name,
                    game.platform,
                    game.family,
                    game.executable,
                    game.args,
                    game.workdir,
                    env_json,
                    game.launch_uri,
                    game.rom_path,
                    game.emulator_id,
                    game.cover_path,
                    game.banner_path,
                    if game.favorite { 1 } else { 0 },
                    if game.hidden { 1 } else { 0 },
                    now_ts(),
                    game.notes,
                ],
            )?;
        }
        Ok(id)
    }

    pub fn toggle_favorite(&self, id: &str) -> Result<bool> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE games SET favorite = CASE WHEN favorite = 0 THEN 1 ELSE 0 END WHERE id = ?1",
            params![id],
        )?;
        let fav: i64 = conn.query_row("SELECT favorite FROM games WHERE id = ?1", params![id], |r| r.get(0))?;
        Ok(fav != 0)
    }

    #[allow(dead_code)]
    pub fn toggle_hidden(&self, id: &str) -> Result<bool> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE games SET hidden = CASE WHEN hidden = 0 THEN 1 ELSE 0 END WHERE id = ?1",
            params![id],
        )?;
        let hid: i64 = conn.query_row("SELECT hidden FROM games WHERE id = ?1", params![id], |r| r.get(0))?;
        Ok(hid != 0)
    }

    pub fn set_cover(&self, id: &str, cover_path: &str) -> Result<()> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE games SET cover_path = ?1 WHERE id = ?2",
            params![cover_path, id],
        )?;
        Ok(())
    }

    pub fn delete_game(&self, id: &str) -> Result<()> {
        let conn = self.conn()?;
        let source: Option<String> = conn
            .query_row("SELECT source FROM games WHERE id = ?1", params![id], |r| r.get(0))
            .optional()?;
        match source.as_deref() {
            Some("manual") => {
                conn.execute("DELETE FROM games WHERE id = ?1", params![id])?;
            }
            Some(_) => {
                conn.execute("UPDATE games SET removed = 1 WHERE id = ?1", params![id])?;
            }
            None => {}
        }
        Ok(())
    }

    pub fn restore_removed_games(&self) -> Result<usize> {
        let conn = self.conn()?;
        conn.execute("UPDATE games SET removed = 0 WHERE removed = 1", [])
    }

    /// Removes auto-imported Linux `.desktop` app entries so only Steam, Lutris, Emulators, and Manual games appear.
    pub fn purge_desktop_games(&self) -> Result<usize> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM games WHERE source = 'desktop'", [])
    }

    pub fn record_launch(&self, id: &str) -> Result<()> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE games SET play_count = play_count + 1, last_played = ?1 WHERE id = ?2",
            params![now_ts(), id],
        )?;
        Ok(())
    }

    pub fn add_play_time(&self, id: &str, secs: u64) -> Result<()> {
        if secs == 0 {
            return Ok(());
        }
        let conn = self.conn()?;
        conn.execute(
            "UPDATE games SET play_time_sec = play_time_sec + ?1 WHERE id = ?2",
            params![secs as i64, id],
        )?;
        Ok(())
    }

    // ── Emulators ────────────────────────────────────────────────────────

    fn row_to_emulator(row: &rusqlite::Row<'_>) -> Result<EmulatorProfile> {
        let alts: String = row.get("alt_executables_json")?;
        let exts: String = row.get("extensions_json")?;
        let dirs_s: String = row.get("rom_dirs_json")?;
        Ok(EmulatorProfile {
            id: row.get("id")?,
            name: row.get("name")?,
            platform: row.get("platform")?,
            family: row.get("family")?,
            executable: row.get("executable")?,
            alt_executables: serde_json::from_str(&alts).unwrap_or_default(),
            args_template: row.get("args_template")?,
            extensions: serde_json::from_str(&exts).unwrap_or_default(),
            rom_dirs: serde_json::from_str(&dirs_s).unwrap_or_default(),
            accent: row.get("accent")?,
            is_custom: row.get::<_, i64>("is_custom")? != 0,
            installed: false,
            resolved_command: String::new(),
        })
    }

    pub fn list_emulators(&self) -> Result<Vec<EmulatorProfile>> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT * FROM emulators ORDER BY family ASC, lower(name) ASC",
        )?;
        let rows = stmt.query_map([], Self::row_to_emulator)?;
        Ok(rows.flatten().collect())
    }

    pub fn get_emulator(&self, id: &str) -> Result<Option<EmulatorProfile>> {
        let conn = self.conn()?;
        conn.query_row(
            "SELECT * FROM emulators WHERE id = ?1",
            params![id],
            Self::row_to_emulator,
        )
        .optional()
    }

    pub fn save_emulator(&self, emu: &EmulatorProfile) -> Result<String> {
        let conn = self.conn()?;
        let id = if emu.id.trim().is_empty() {
            format!("custom_{}", &Uuid::new_v4().to_string()[..8])
        } else {
            emu.id.clone()
        };
        let is_custom_existing: Option<i64> = conn
            .query_row("SELECT is_custom FROM emulators WHERE id = ?1", params![id], |r| r.get(0))
            .optional()?;
        let is_custom = is_custom_existing.unwrap_or(1);

        conn.execute(
            "INSERT INTO emulators (
                id, name, platform, family, executable,
                alt_executables_json, args_template, extensions_json,
                rom_dirs_json, accent, is_custom
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                platform = excluded.platform,
                family = excluded.family,
                executable = excluded.executable,
                alt_executables_json = excluded.alt_executables_json,
                args_template = excluded.args_template,
                extensions_json = excluded.extensions_json,
                rom_dirs_json = excluded.rom_dirs_json,
                accent = excluded.accent",
            params![
                id,
                emu.name.trim(),
                emu.platform.trim(),
                emu.family.trim(),
                emu.executable.trim(),
                serde_json::to_string(&emu.alt_executables).unwrap_or_else(|_| "[]".into()),
                emu.args_template.trim(),
                serde_json::to_string(&emu.extensions).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(&emu.rom_dirs).unwrap_or_else(|_| "[]".into()),
                emu.accent,
                is_custom,
            ],
        )?;
        Ok(id)
    }

    pub fn delete_emulator(&self, id: &str) -> Result<bool> {
        let conn = self.conn()?;
        let n = conn.execute(
            "DELETE FROM emulators WHERE id = ?1 AND is_custom = 1",
            params![id],
        )?;
        Ok(n > 0)
    }
}
