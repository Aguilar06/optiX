use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub source: String, // steam, lutris, emulator, heroic, desktop, manual
    pub source_id: String,
    pub name: String,
    pub platform: String,
    pub family: String,
    pub executable: String,
    pub args: String,
    pub workdir: String,
    pub env: HashMap<String, String>,
    pub launch_uri: String,
    pub rom_path: String,
    pub emulator_id: String,
    pub cover_path: String,
    pub banner_path: String,
    pub favorite: bool,
    pub hidden: bool,
    pub removed: bool,
    pub play_count: u32,
    pub play_time_sec: u64,
    pub last_played: i64,
    pub added_at: i64,
    pub notes: String,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            id: String::new(),
            source: "manual".to_string(),
            source_id: String::new(),
            name: String::new(),
            platform: "PC".to_string(),
            family: "Otros".to_string(),
            executable: String::new(),
            args: String::new(),
            workdir: String::new(),
            env: HashMap::new(),
            launch_uri: String::new(),
            rom_path: String::new(),
            emulator_id: String::new(),
            cover_path: String::new(),
            banner_path: String::new(),
            favorite: false,
            hidden: false,
            removed: false,
            play_count: 0,
            play_time_sec: 0,
            last_played: 0,
            added_at: 0,
            notes: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorProfile {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub family: String,
    pub executable: String,
    pub alt_executables: Vec<String>,
    pub args_template: String,
    pub extensions: Vec<String>,
    pub rom_dirs: Vec<String>,
    pub accent: String,
    pub is_custom: bool,
    #[serde(skip)]
    pub installed: bool,
    #[serde(skip)]
    pub resolved_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sound_enabled: bool,
    pub ambient_enabled: bool,
    pub master_volume: f32,
    pub ambient_volume: f32,
    pub crt_scanlines: bool,
    pub rize_glitch_intensity: f32,
    pub wireframe_speed: f32,
    pub default_view: String, // "discs" | "grid"
    pub steamgriddb_api_key: String,
    pub auto_fetch_covers: bool,
    pub mute_when_unfocused: bool,
    pub minimize_on_launch: bool,
    pub show_hidden: bool,
    pub fullscreen: bool,
    pub borderless_window: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound_enabled: true,
            ambient_enabled: true,
            master_volume: 0.65,
            ambient_volume: 0.30,
            crt_scanlines: true,
            rize_glitch_intensity: 0.72,
            wireframe_speed: 1.0,
            default_view: "discs".to_string(),
            steamgriddb_api_key: String::new(),
            auto_fetch_covers: true,
            mute_when_unfocused: true,
            minimize_on_launch: false,
            show_hidden: false,
            fullscreen: false,
            borderless_window: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverCandidate {
    pub provider: String,
    pub title: String,
    pub url: String,
    pub thumb: String,
}

#[derive(Debug, Clone)]
pub struct ImportReport {
    #[allow(dead_code)]
    pub source: String,
    pub found: usize,
    pub added: usize,
    pub message: String,
}
