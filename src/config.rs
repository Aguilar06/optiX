use crate::models::EmulatorProfile;
use std::fs;
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("optix");
    let legacy = base.join("gdisks");

    // Seamless one-time migration from legacy `gdisks` data dir so user keeps DB, covers & API key!
    if !dir.join("library.db").exists() && legacy.join("library.db").exists() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::copy(legacy.join("library.db"), dir.join("library.db"));
        let legacy_covers = legacy.join("covers");
        let new_covers = dir.join("covers");
        if legacy_covers.is_dir() {
            let _ = fs::create_dir_all(&new_covers);
            if let Ok(entries) = fs::read_dir(&legacy_covers) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file() {
                        if let Some(name) = p.file_name() {
                            let _ = fs::copy(&p, new_covers.join(name));
                        }
                    }
                }
            }
        }
    }

    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn covers_dir() -> PathBuf {
    let dir = data_dir().join("covers");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn db_path() -> PathBuf {
    data_dir().join("library.db")
}

fn s(v: &str) -> String {
    v.to_string()
}

fn sv(items: &[&str]) -> Vec<String> {
    items.iter().map(|x| x.to_string()).collect()
}

pub fn default_emulators() -> Vec<EmulatorProfile> {
    vec![
        // ── PlayStation ──────────────────────────────────────────────────
        EmulatorProfile {
            id: s("duckstation"),
            name: s("DuckStation"),
            platform: s("PlayStation 1"),
            family: s("PlayStation"),
            executable: s("duckstation-qt"),
            alt_executables: sv(&["duckstation", "flatpak run org.duckstation.DuckStation"]),
            args_template: s("-fullscreen -- \"{rom}\""),
            extensions: sv(&[".chd", ".cue", ".bin", ".iso", ".pbp", ".m3u"]),
            rom_dirs: vec![],
            accent: s("#9d7bff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("pcsx2"),
            name: s("PCSX2"),
            platform: s("PlayStation 2"),
            family: s("PlayStation"),
            executable: s("pcsx2-qt"),
            alt_executables: sv(&["pcsx2", "flatpak run net.pcsx2.PCSX2"]),
            args_template: s("-fullscreen -batch -- \"{rom}\""),
            extensions: sv(&[".chd", ".iso", ".cso", ".gz", ".bin", ".m3u"]),
            rom_dirs: vec![],
            accent: s("#7b88ff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("rpcs3"),
            name: s("RPCS3"),
            platform: s("PlayStation 3"),
            family: s("PlayStation"),
            executable: s("rpcs3"),
            alt_executables: sv(&["flatpak run net.rpcs3.RPCS3"]),
            args_template: s("--no-gui \"{rom}\""),
            extensions: sv(&[".iso", ".bin", ".pkg"]),
            rom_dirs: vec![],
            accent: s("#8c65ff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("ppsspp"),
            name: s("PPSSPP"),
            platform: s("PlayStation Portable"),
            family: s("PlayStation"),
            executable: s("PPSSPPSDL"),
            alt_executables: sv(&["PPSSPPQt", "ppsspp", "flatpak run org.ppsspp.PPSSPP"]),
            args_template: s("--fullscreen \"{rom}\""),
            extensions: sv(&[".iso", ".cso", ".chd", ".pbp"]),
            rom_dirs: vec![],
            accent: s("#b185ff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        // ── Nintendo ─────────────────────────────────────────────────────
        EmulatorProfile {
            id: s("rmg"),
            name: s("Rosalie's Mupen GUI (RMG)"),
            platform: s("Nintendo 64"),
            family: s("Nintendo"),
            executable: s("RMG"),
            alt_executables: sv(&["rmg", "flatpak run com.github.Rosalie241.RMG"]),
            args_template: s("-n -f -q \"{rom}\""),
            extensions: sv(&[".z64", ".n64", ".v64", ".zip", ".7z"]),
            rom_dirs: vec![],
            accent: s("#b87aff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("dolphin"),
            name: s("Dolphin"),
            platform: s("GameCube / Wii"),
            family: s("Nintendo"),
            executable: s("dolphin-emu"),
            alt_executables: sv(&["dolphin-emu-nogui", "flatpak run org.DolphinEmu.dolphin-emu"]),
            args_template: s("-b -e \"{rom}\""),
            extensions: sv(&[".rvz", ".iso", ".gcm", ".gcz", ".wbfs", ".wia", ".ciso", ".dol"]),
            rom_dirs: vec![],
            accent: s("#b87aff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("cemu"),
            name: s("Cemu"),
            platform: s("Wii U"),
            family: s("Nintendo"),
            executable: s("cemu"),
            alt_executables: sv(&["Cemu", "flatpak run info.cemu.Cemu"]),
            args_template: s("-f -g \"{rom}\""),
            extensions: sv(&[".wua", ".wux", ".wud", ".rpx"]),
            rom_dirs: vec![],
            accent: s("#79b8ff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("melonds"),
            name: s("melonDS"),
            platform: s("Nintendo DS"),
            family: s("Nintendo"),
            executable: s("melonDS"),
            alt_executables: sv(&["melonds", "flatpak run net.kuribo64.melonDS"]),
            args_template: s("\"{rom}\""),
            extensions: sv(&[".nds", ".dsi", ".zip", ".7z"]),
            rom_dirs: vec![],
            accent: s("#c084ff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("mgba"),
            name: s("mGBA"),
            platform: s("Game Boy Advance"),
            family: s("Nintendo"),
            executable: s("mgba-qt"),
            alt_executables: sv(&["mgba", "flatpak run io.mgba.mGBA"]),
            args_template: s("-f \"{rom}\""),
            extensions: sv(&[".gba", ".gbc", ".gb", ".zip", ".7z"]),
            rom_dirs: vec![],
            accent: s("#9f6eff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("switch"),
            name: s("Ryujinx / Eden / Yuzu"),
            platform: s("Nintendo Switch"),
            family: s("Nintendo"),
            executable: s("ryujinx"),
            alt_executables: sv(&[
                "Ryujinx",
                "eden",
                "citron",
                "yuzu",
                "flatpak run org.ryujinx.Ryujinx",
            ]),
            args_template: s("\"{rom}\""),
            extensions: sv(&[".nsp", ".xci", ".nca", ".nro"]),
            rom_dirs: vec![],
            accent: s("#df68ff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("azahar"),
            name: s("Azahar / Citra"),
            platform: s("Nintendo 3DS"),
            family: s("Nintendo"),
            executable: s("azahar"),
            alt_executables: sv(&[
                "lime3ds",
                "citra-qt",
                "citra",
                "flatpak run org.azahar_emu.Azahar",
            ]),
            args_template: s("\"{rom}\""),
            extensions: sv(&[".3ds", ".cci", ".cxi", ".cia"]),
            rom_dirs: vec![],
            accent: s("#cf78ff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        // ── Xbox / Sega ──────────────────────────────────────────────────
        EmulatorProfile {
            id: s("xemu"),
            name: s("xemu"),
            platform: s("Original Xbox"),
            family: s("Xbox / Sega"),
            executable: s("xemu"),
            alt_executables: sv(&["flatpak run app.xemu.xemu"]),
            args_template: s("-full-screen -dvd_path \"{rom}\""),
            extensions: sv(&[".xiso", ".iso"]),
            rom_dirs: vec![],
            accent: s("#c06cff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("xenia"),
            name: s("Xenia"),
            platform: s("Xbox 360"),
            family: s("Xbox / Sega"),
            executable: s("xenia_canary"),
            alt_executables: sv(&["xenia", "xenia-canary"]),
            args_template: s("--fullscreen \"{rom}\""),
            extensions: sv(&[".iso", ".xex", ".zar"]),
            rom_dirs: vec![],
            accent: s("#9e5cff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        EmulatorProfile {
            id: s("flycast"),
            name: s("Flycast"),
            platform: s("Sega Dreamcast"),
            family: s("Xbox / Sega"),
            executable: s("flycast"),
            alt_executables: sv(&["flatpak run org.flycast.Flycast"]),
            args_template: s("\"{rom}\""),
            extensions: sv(&[".chd", ".cdi", ".gdi", ".cue", ".zip"]),
            rom_dirs: vec![],
            accent: s("#ff73d6"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
        // ── Multi-Sistema ────────────────────────────────────────────────
        EmulatorProfile {
            id: s("retroarch"),
            name: s("RetroArch"),
            platform: s("Multi-Sistema"),
            family: s("Multi-Sistema"),
            executable: s("retroarch"),
            alt_executables: sv(&["flatpak run org.libretro.RetroArch"]),
            args_template: s("-f \"{rom}\""),
            extensions: sv(&[
                ".sfc", ".smc", ".nes", ".md", ".gen", ".n64", ".z64", ".v64", ".chd", ".zip",
            ]),
            rom_dirs: vec![],
            accent: s("#8e7dff"),
            is_custom: false,
            installed: false,
            resolved_command: String::new(),
        },
    ]
}
