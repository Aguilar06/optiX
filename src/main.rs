mod audio;
mod config;
mod covers;
mod db;
mod dialogs;
mod gamepad;
mod importers;
mod launcher;
mod models;
mod ui;

use eframe::egui;
use std::sync::Arc;

const RIZE_ORB_PNG: &[u8] = include_bytes!("../assets/rize_orb.png");
const DISC_BASE_PNG: &[u8] = include_bytes!("../assets/disc_base.png");
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/optix_icon.png");
const BG_Y2K_RIZE_JPG: &[u8] = include_bytes!("../assets/bg_y2k_rize.jpg");

fn load_window_icon() -> Option<Arc<egui::IconData>> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }))
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let capture_dir = args
        .windows(2)
        .find(|w| w[0] == "--capture-screenshots")
        .map(|w| std::path::PathBuf::from(&w[1]));

    let saved_settings = db::Database::open_default()
        .map(|d| d.load_settings())
        .unwrap_or_default();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("OptiX — Y2K Purple Game Launcher")
        .with_inner_size([1320.0, 820.0])
        .with_min_inner_size([980.0, 640.0])
        .with_app_id("optix")
        .with_fullscreen(capture_dir.is_none() && saved_settings.fullscreen)
        .with_decorations(
            capture_dir.is_some()
                || (!saved_settings.fullscreen && !saved_settings.borderless_window),
        );

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "OptiX",
        options,
        Box::new(move |cc| {
            let mut app = ui::GdisksApp::new(cc, RIZE_ORB_PNG, DISC_BASE_PNG, BG_Y2K_RIZE_JPG);
            if let Some(dir) = capture_dir {
                app.enable_screenshot_capture(dir);
            }
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::db::Database;
    use crate::importers::emulators::{clean_rom_title, scan_emulator_roms};
    use crate::importers::lutris::import_lutris_games_from;
    use crate::importers::steam::import_steam_games_from;
    use crate::launcher::build_launch_command;
    use crate::models::Game;
    use rusqlite::Connection;
    use std::fs;
    use std::path::PathBuf;
    use uuid::Uuid;

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("gdisks_test_{}_{}", name, Uuid::new_v4()));
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn test_clean_rom_title() {
        assert_eq!(
            clean_rom_title("Halo - Combat Evolved (USA) (Rev 1).xiso.iso"),
            "Halo - Combat Evolved"
        );
        assert_eq!(
            clean_rom_title("Persona_3_FES_[SLUS-21621].chd"),
            "Persona 3 FES"
        );
        assert_eq!(
            crate::covers::libretro_systems_for_platform("Nintendo 64"),
            &["Nintendo - Nintendo 64"]
        );
        assert_eq!(
            crate::covers::libretro_systems_for_platform("PlayStation 2"),
            &["Sony - PlayStation 2"]
        );
        assert_eq!(
            crate::covers::clean_search_title("Super.Mario.64.(USA).z64"),
            "Super Mario 64 z64"
        );
    }

    #[test]
    fn test_db_steam_lutris_and_emulator_pipeline() {
        let root = temp_dir("pipeline");
        let db = Database::open(root.join("test.db")).unwrap();

        // 1. Preconfigured emulator profiles seeded
        let emus = db.list_emulators().unwrap();
        assert!(emus.iter().any(|e| e.id == "pcsx2"));
        assert!(emus.iter().any(|e| e.id == "dolphin"));
        assert!(emus.iter().any(|e| e.id == "xemu"));
        assert!(emus.iter().any(|e| e.id == "flycast"));

        // 2. Fake Steam library
        let steam_root = root.join("Steam");
        let sa = steam_root.join("steamapps");
        fs::create_dir_all(&sa).unwrap();
        fs::write(
            sa.join("appmanifest_367520.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\"367520\"\n\t\"name\"\t\"Hollow Knight\"\n}\n",
        )
        .unwrap();
        fs::write(
            sa.join("appmanifest_1493710.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\"1493710\"\n\t\"name\"\t\"Proton Experimental\"\n}\n",
        )
        .unwrap();
        let steam_rep = import_steam_games_from(&db, &[steam_root]);
        assert_eq!(steam_rep.found, 1);
        assert_eq!(steam_rep.added, 1);

        // 3. Fake Lutris pga.db
        let lutris_dir = root.join("lutris");
        fs::create_dir_all(&lutris_dir).unwrap();
        let pga = lutris_dir.join("pga.db");
        {
            let conn = Connection::open(&pga).unwrap();
            conn.execute_batch(
                "CREATE TABLE games (id INTEGER PRIMARY KEY, name TEXT, slug TEXT, runner TEXT, platform TEXT, installed INTEGER, hidden INTEGER);
                 INSERT INTO games VALUES (42, 'Cyberpunk 2077', 'cyberpunk-2077', 'wine', 'Windows', 1, 0);
                 INSERT INTO games VALUES (43, 'Uninstalled Game', 'uninstalled', 'wine', 'Windows', 0, 0);",
            )
            .unwrap();
        }
        let lutris_rep = import_lutris_games_from(&db, &[(pga, lutris_dir)]);
        assert_eq!(lutris_rep.found, 1);
        assert_eq!(lutris_rep.added, 1);

        // 4. Fake ROM folder for PCSX2 (also testing .cue skips .bin)
        let roms = root.join("ps2_roms");
        fs::create_dir_all(&roms).unwrap();
        fs::write(roms.join("Silent Hill 2 (USA).chd"), b"fake").unwrap();
        let sub = roms.join("mgs");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("MGS2.cue"), b"cue").unwrap();
        fs::write(sub.join("MGS2.bin"), b"bin").unwrap();

        let mut pcsx2 = db.get_emulator("pcsx2").unwrap().unwrap();
        pcsx2.rom_dirs = vec![roms.to_string_lossy().to_string()];
        db.save_emulator(&pcsx2).unwrap();

        let rom_rep = scan_emulator_roms(&db, "pcsx2");
        assert_eq!(rom_rep.found, 1); // .chd matched; .cue is not in pcsx2 default extensions, .bin ignored due to .cue

        // 5. Launch command checks
        let games = db.list_games(false).unwrap();
        assert_eq!(games.len(), 3);
        let sh2 = games.iter().find(|g| g.name == "Silent Hill 2").unwrap();
        let (cmd, _) = build_launch_command(sh2, Some(&pcsx2)).unwrap();
        assert!(cmd.iter().any(|c| c.contains("Silent Hill 2")));

        let manual = Game {
            source: "manual".into(),
            name: "Custom AppImage".into(),
            executable: "/opt/games/test.AppImage".into(),
            args: "--fullscreen".into(),
            ..Game::default()
        };
        let (mcmd, _) = build_launch_command(&manual, None).unwrap();
        assert_eq!(mcmd, vec!["/opt/games/test.AppImage", "--fullscreen"]);

        let _ = fs::remove_dir_all(root);
    }
}

