use crate::audio::XboxAudio;
use crate::covers::{
    auto_fetch_cover_for_game, download_cover, import_local_cover, search_covers_online,
    verify_steamgriddb_key,
};
use crate::db::Database;
use crate::dialogs::{run_native_picker, DialogKind, DialogTarget};
use crate::gamepad::{GamepadInput, PadAction};
use crate::importers::{
    detect_emulator_statuses, import_heroic_games, import_lutris_games, import_steam_games,
    scan_all_emulators, scan_emulator_roms,
};
use crate::launcher::{launch_game, RunningTracker};
use crate::models::{CoverCandidate, EmulatorProfile, Game, ImportReport, Settings};
use crate::ui::discs::{draw_spinning_disc, DiscTextureCache};
use crate::ui::orb::{draw_rize_xbox_orb, draw_xbox_home_blades};
use crate::ui::theme::{
    apply_xbox_purple_theme, format_playtime, source_badge_color, CRIMSON_RIZE, GLASS_BORDER,
    GLASS_BORDER_DIM, GLASS_DARK, GLASS_PANEL, OK_GLOW, PURPLE_CORE,
    PURPLE_ELECTRIC, PURPLE_LIGHT, SELECT_BAR_FILL, SELECT_BAR_GLOSS, SELECT_BAR_RIM, SELECT_TEXT,
    TEXT_BRIGHT, TEXT_MUTED, TEXT_SOFT, WARN_GLOW, WIRE_TENDRIL,
};
use crate::ui::wireframe::{draw_xbox_wireframe_bg, BgCamera};
use crate::ui::xbox_panels::{
    chamfer_poly, draw_orb_transition_overlay, draw_settings_orb_icon, draw_translucent_orb_shell,
    draw_xbox_button, draw_xbox_footer, draw_xbox_menu_row, draw_xbox_panel, SettingsOrbIcon,
};
use egui::{
    Align2, Color32, ColorImage, FontId, Frame, Key, Margin, Pos2, Rect, RichText, ScrollArea,
    Sense, Shape, Stroke, TextEdit, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Library,
    GameDetail, // Frame 01:02 Xbox single-item action screen!
    Emulators,  // Frames 01:10-01:40 Xbox Music / Audio CD layout!
    Sources,    // Frames 02:05 / 04:25 Xbox Live / Network Settings layout!
    Settings,   // Frames 03:20-05:55 Xbox Settings + dynamic icon orb!
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsSub {
    Root,
    Audio,
    VideoCrt,
    Covers,
    Library,
    SystemInfo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LibraryFilter {
    All,
    Favorites,
    Steam,
    Lutris,
    Emulators,
    Manual,
}

impl LibraryFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "TODOS",
            Self::Favorites => "FAVORITOS",
            Self::Steam => "STEAM",
            Self::Lutris => "LUTRIS",
            Self::Emulators => "EMULADORES",
            Self::Manual => "MANUAL",
        }
    }

    const ALL: [Self; 6] = [
        Self::All,
        Self::Favorites,
        Self::Steam,
        Self::Lutris,
        Self::Emulators,
        Self::Manual,
    ];
}

enum ActiveModal {
    None,
    ManualGame,
    EditGame(Game),
    CoverSearch(Game),
    EditEmulator {
        profile: EmulatorProfile,
        ext_text: String,
        is_new: bool,
    },
}

enum BgMessage {
    ImportFinished(Vec<ImportReport>),
    CoverSearchResults {
        game_id: String,
        results: Vec<CoverCandidate>,
    },
    CoverApplied {
        game_id: String,
        path: String,
        ok: bool,
        message: String,
    },
    AutoCoverProgress {
        game_id: String,
        path: String,
        done: usize,
        total: usize,
    },
    AutoCoverFinished {
        updated: usize,
        total: usize,
        error: Option<String>,
    },
    DialogPicked {
        target: DialogTarget,
        path: Option<PathBuf>,
    },
}

struct ManualGameForm {
    name: String,
    platform: String,
    family: String,
    executable: String,
    args: String,
    workdir: String,
    launch_uri: String,
    rom_path: String,
    emulator_id: String,
    cover_path: String,
    notes: String,
}

impl Default for ManualGameForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            platform: "PC".into(),
            family: "Otros".into(),
            executable: String::new(),
            args: String::new(),
            workdir: String::new(),
            launch_uri: String::new(),
            rom_path: String::new(),
            emulator_id: String::new(),
            cover_path: String::new(),
            notes: String::new(),
        }
    }
}

pub struct GdisksApp {
    db: Database,
    settings: Settings,
    audio: XboxAudio,
    gamepad: GamepadInput,
    running: RunningTracker,

    screen: Screen,
    transition_start: Option<Instant>,
    cam_yaw: f32,
    cam_pitch: f32,
    cam_zoom: f32,
    cam_parallax: Vec2,

    // Home state
    home_blade_idx: usize,
    last_hovered_blade: Option<usize>,

    // Library (Xbox Curved Arc Disc Wheel) state
    games: Vec<Game>,
    filter: LibraryFilter,
    search_query: String,
    selected_game_idx: usize,
    library_arc_scroll: f32,
    wheel_accum: f32,
    detail_game_id: Option<String>,
    detail_btn_idx: usize,

    // Emulators (Xbox Audio CD style) state
    emulators: Vec<EmulatorProfile>,
    emu_family_idx: usize,
    selected_emu_idx: usize,

    // Sources (Xbox Network Settings style) state
    selected_source_idx: usize,

    // Settings (Xbox Settings + Dynamic Orb) state
    settings_sub: SettingsSub,
    selected_setting_idx: usize,

    // Spin & launch feedback
    launching_game_id: Option<String>,
    launch_spin_until: Option<Instant>,

    // Authentic Xbox Modal state
    modal: ActiveModal,
    manual_form: ManualGameForm,
    cover_query: String,
    cover_results: Vec<CoverCandidate>,
    cover_searching: bool,

    // Background worker channel
    tx: Sender<BgMessage>,
    rx: Receiver<BgMessage>,
    busy_label: Option<String>,
    cover_sync_active: bool,
    dialog_open: bool,
    toast: Option<(String, Color32, Instant)>,

    // GPU textures
    rize_texture: Option<TextureHandle>,
    plain_disc_texture: Option<TextureHandle>,
    bg_y2k_texture: Option<TextureHandle>,
    disc_cache: DiscTextureCache,

    // Optional automated screenshot capture sequence (`--capture-screenshots <dir>`)
    capture_dir: Option<PathBuf>,
    capture_step: usize,
    capture_wait_frames: u32,
    capture_requested: bool,
}

const EMU_FAMILIES: [&str; 5] = [
    "Todos",
    "PlayStation",
    "Nintendo",
    "Xbox / Sega",
    "Multi-Sistema",
];

impl GdisksApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        rize_png: &[u8],
        disc_base_png: &[u8],
        bg_y2k_jpg: &[u8],
    ) -> Self {
        apply_xbox_purple_theme(&cc.egui_ctx);

        let db = Database::open_default().expect("No se pudo abrir la base de datos de OptiX");
        // Purge previously auto-imported Linux .desktop apps so only Steam, Lutris, Emulators & Manual games appear
        let _ = db.purge_desktop_games();
        let settings = db.load_settings();
        let games = db.list_games(settings.show_hidden).unwrap_or_default();
        let emulators = detect_emulator_statuses(&db);

        let audio = XboxAudio::new(
            settings.sound_enabled,
            settings.ambient_enabled,
            settings.master_volume,
            settings.ambient_volume,
        );
        let gamepad = GamepadInput::new();

        let rize_texture = image::load_from_memory(rize_png).ok().map(|img| {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            cc.egui_ctx
                .load_texture("rize_orb_portrait", ci, TextureOptions::LINEAR)
        });

        let plain_disc_texture = image::load_from_memory(disc_base_png).ok().map(|img| {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            cc.egui_ctx
                .load_texture("plain_optical_disc", ci, TextureOptions::LINEAR)
        });

        let bg_y2k_texture = image::load_from_memory(bg_y2k_jpg).ok().map(|img| {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            cc.egui_ctx
                .load_texture("bg_y2k_rize_wallpaper", ci, TextureOptions::LINEAR)
        });

        let (tx, rx) = mpsc::channel();

        let mut app = Self {
            db,
            settings,
            audio,
            gamepad,
            running: RunningTracker::default(),
            screen: Screen::Home,
            transition_start: None,
            cam_yaw: 0.0,
            cam_pitch: 0.0,
            cam_zoom: 1.0,
            cam_parallax: Vec2::ZERO,
            home_blade_idx: 0,
            last_hovered_blade: None,
            games,
            filter: LibraryFilter::All,
            search_query: String::new(),
            selected_game_idx: 0,
            library_arc_scroll: 0.0,
            wheel_accum: 0.0,
            detail_game_id: None,
            detail_btn_idx: 0,
            emulators,
            emu_family_idx: 0,
            selected_emu_idx: 0,
            selected_source_idx: 0,
            settings_sub: SettingsSub::Root,
            selected_setting_idx: 0,
            launching_game_id: None,
            launch_spin_until: None,
            modal: ActiveModal::None,
            manual_form: ManualGameForm::default(),
            cover_query: String::new(),
            cover_results: Vec::new(),
            cover_searching: false,
            tx,
            rx,
            busy_label: None,
            cover_sync_active: false,
            dialog_open: false,
            toast: None,
            rize_texture,
            plain_disc_texture,
            bg_y2k_texture,
            disc_cache: DiscTextureCache::new(disc_base_png),
            capture_dir: None,
            capture_step: 0,
            capture_wait_frames: 0,
            capture_requested: false,
        };

        if app.games.is_empty() {
            app.trigger_sync_all();
        } else if app.settings.auto_fetch_covers {
            app.trigger_auto_fetch_covers(true);
        }
        app
    }

    pub fn enable_screenshot_capture(&mut self, dir: PathBuf) {
        let _ = std::fs::create_dir_all(&dir);
        self.audio.set_suspended(true);
        self.capture_dir = Some(dir);
        self.capture_step = 0;
        self.capture_wait_frames = 18;
        self.capture_requested = false;
        self.screen = Screen::Home;
        self.transition_start = None;
    }

    fn tick_screenshot_capture(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.capture_dir.clone() else {
            return;
        };
        let steps: &[(&str, Screen)] = &[
            ("home.png", Screen::Home),
            ("library.png", Screen::Library),
            ("emulators.png", Screen::Emulators),
            ("settings.png", Screen::Settings),
        ];

        // Check if screenshot arrived this frame
        let arrived = ctx.input(|i| {
            i.raw.events.iter().find_map(|ev| match ev {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });

        if let Some(img) = arrived {
            if let Some((fname, _)) = steps.get(self.capture_step) {
                let out = dir.join(fname);
                let [w, h] = img.size;
                let mut rgba = Vec::with_capacity(w * h * 4);
                for px in &img.pixels {
                    rgba.extend_from_slice(&px.to_srgba_unmultiplied());
                }
                let _ = image::save_buffer(
                    &out,
                    &rgba,
                    w as u32,
                    h as u32,
                    image::ColorType::Rgba8,
                );
            }
            self.capture_requested = false;
            self.capture_step += 1;
            if let Some((_, next_screen)) = steps.get(self.capture_step) {
                self.screen = *next_screen;
                self.transition_start = None;
                self.settings_sub = SettingsSub::Root;
                if *next_screen == Screen::Library && self.games.len() > 2 {
                    self.selected_game_idx = 1;
                    self.library_arc_scroll = 1.0;
                }
                self.capture_wait_frames = 18;
            } else {
                self.capture_dir = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }

        if self.capture_requested {
            return;
        }
        if self.capture_wait_frames > 0 {
            self.capture_wait_frames -= 1;
            return;
        }
        self.capture_requested = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
    }

    fn navigate_to(&mut self, target: Screen, play_forward: bool) {
        if self.screen != target {
            if target == Screen::Emulators {
                // Re-detect newly installed native/Flatpak emulators live whenever opening Emulators!
                self.emulators = detect_emulator_statuses(&self.db);
            }
            self.screen = target;
            self.transition_start = Some(Instant::now());
            if play_forward {
                self.audio.play_select();
            } else {
                self.audio.play_back();
            }
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>, color: Color32) {
        self.toast = Some((msg.into(), color, Instant::now() + Duration::from_secs(4)));
    }

    fn reload_data(&mut self) {
        self.games = self
            .db
            .list_games(self.settings.show_hidden)
            .unwrap_or_default();
        self.emulators = detect_emulator_statuses(&self.db);
    }

    fn filtered_games(&self) -> Vec<Game> {
        let q = self.search_query.trim().to_ascii_lowercase();
        self.games
            .iter()
            .filter(|g| {
                // Never show generic Linux desktop apps
                if g.source == "desktop" {
                    return false;
                }
                let pass = match self.filter {
                    LibraryFilter::All => true,
                    LibraryFilter::Favorites => g.favorite,
                    LibraryFilter::Steam => g.source == "steam",
                    LibraryFilter::Lutris => g.source == "lutris",
                    LibraryFilter::Emulators => g.source == "emulator",
                    LibraryFilter::Manual => {
                        matches!(g.source.as_str(), "manual" | "heroic")
                    }
                };
                if !pass {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                g.name.to_ascii_lowercase().contains(&q)
                    || g.platform.to_ascii_lowercase().contains(&q)
                    || g.family.to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    }

    fn filtered_emulators(&self) -> Vec<EmulatorProfile> {
        let fam = EMU_FAMILIES[self.emu_family_idx];
        self.emulators
            .iter()
            .filter(|e| fam == "Todos" || e.family == fam || (fam == "Multi-Sistema" && e.is_custom))
            .cloned()
            .collect()
    }

    fn trigger_sync_source(&mut self, source: &'static str, emu_id: Option<String>) {
        if self.busy_label.is_some() {
            return;
        }
        self.busy_label = Some(format!("SINCRONIZANDO {}...", source.to_uppercase()));
        let db = self.db.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let reports = match source {
                "Steam" => vec![import_steam_games(&db)],
                "Lutris" => vec![import_lutris_games(&db)],
                "Heroic" => vec![import_heroic_games(&db)],
                "Emulador" => {
                    if let Some(id) = emu_id {
                        vec![scan_emulator_roms(&db, &id)]
                    } else {
                        vec![scan_all_emulators(&db)]
                    }
                }
                _ => vec![
                    import_steam_games(&db),
                    import_lutris_games(&db),
                    scan_all_emulators(&db),
                ],
            };
            let _ = tx.send(BgMessage::ImportFinished(reports));
        });
    }

    fn open_picker(&mut self, title: &'static str, kind: DialogKind, target: DialogTarget) {
        if self.dialog_open {
            return;
        }
        self.dialog_open = true;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let path = run_native_picker(title, kind);
            let _ = tx.send(BgMessage::DialogPicked { target, path });
        });
    }

    fn trigger_sync_all(&mut self) {
        self.trigger_sync_source("todas las fuentes", None);
    }

    fn trigger_auto_fetch_covers(&mut self, only_missing: bool) {
        if self.cover_sync_active {
            return;
        }
        let targets: Vec<Game> = self
            .games
            .iter()
            .filter(|g| {
                !only_missing
                    || g.cover_path.trim().is_empty()
                    || !std::path::Path::new(&g.cover_path).is_file()
            })
            .cloned()
            .collect();

        if targets.is_empty() {
            if !only_missing {
                self.show_toast("NO HAY DISCOS EN LA BIBLIOTECA", WARN_GLOW);
            }
            return;
        }

        self.cover_sync_active = true;
        let total = targets.len();
        self.busy_label = Some(format!("BUSCANDO PORTADAS (0/{})...", total));
        let key = self.settings.steamgriddb_api_key.clone();
        let db = self.db.clone();
        let tx = self.tx.clone();

        thread::spawn(move || {
            // If user provided a SteamGridDB key, verify it upfront so invalid keys report clearly
            if !key.trim().is_empty() {
                if let Err(err) = verify_steamgriddb_key(&key) {
                    let _ = tx.send(BgMessage::AutoCoverFinished {
                        updated: 0,
                        total,
                        error: Some(err),
                    });
                    return;
                }
            }

            let mut updated = 0usize;
            for (idx, g) in targets.iter().enumerate() {
                if let Ok(path) = auto_fetch_cover_for_game(
                    &g.id,
                    &g.name,
                    &g.source,
                    &g.source_id,
                    &g.platform,
                    &g.rom_path,
                    &key,
                ) {
                    let _ = db.set_cover(&g.id, &path);
                    updated += 1;
                    let _ = tx.send(BgMessage::AutoCoverProgress {
                        game_id: g.id.clone(),
                        path,
                        done: idx + 1,
                        total,
                    });
                } else {
                    let _ = tx.send(BgMessage::AutoCoverProgress {
                        game_id: g.id.clone(),
                        path: String::new(),
                        done: idx + 1,
                        total,
                    });
                }
            }

            let _ = tx.send(BgMessage::AutoCoverFinished {
                updated,
                total,
                error: None,
            });
        });
    }

    fn trigger_launch(&mut self, game: &Game, ctx: &egui::Context) {
        if self.running.is_game_busy(&game.id) {
            self.audio.play_back();
            self.show_toast(
                format!("'{}' YA SE ESTÁ EJECUTANDO", game.name.to_uppercase()),
                WARN_GLOW,
            );
            return;
        }
        match launch_game(&self.db, game, &self.running) {
            Ok(_) => {
                self.audio.play_launch();
                // Immediately suspend ambient drone so it never plays over the game!
                self.audio.set_suspended(true);
                self.launching_game_id = Some(game.id.clone());
                self.launch_spin_until = Some(Instant::now() + Duration::from_secs(3));
                self.show_toast(format!("INICIANDO {}...", game.name.to_uppercase()), OK_GLOW);
                self.reload_data();
                if self.settings.minimize_on_launch {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
            }
            Err(err) => self.show_toast(err, CRIMSON_RIZE),
        }
    }

    fn open_game_detail(&mut self, game: &Game) {
        self.detail_game_id = Some(game.id.clone());
        self.detail_btn_idx = 0;
        self.navigate_to(Screen::GameDetail, true);
    }

    fn poll_bg_messages(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                BgMessage::ImportFinished(reports) => {
                    self.busy_label = None;
                    self.reload_data();
                    let found: usize = reports.iter().map(|r| r.found).sum();
                    let added: usize = reports.iter().map(|r| r.added).sum();
                    let text = if reports.len() == 1 {
                        reports[0].message.clone()
                    } else {
                        format!(
                            "SINCRONIZACIÓN LISTA: {} JUEGOS ({} NUEVOS)",
                            found, added
                        )
                    };
                    self.show_toast(text, OK_GLOW);
                    if self.settings.auto_fetch_covers {
                        self.trigger_auto_fetch_covers(true);
                    }
                }
                BgMessage::CoverSearchResults { game_id, results } => {
                    if let ActiveModal::CoverSearch(g) = &self.modal {
                        if g.id == game_id {
                            self.cover_searching = false;
                            self.cover_results = results;
                            if self.cover_results.is_empty() {
                                self.show_toast("SIN RESULTADOS DE PORTADA ONLINE", WARN_GLOW);
                            }
                        }
                    }
                }
                BgMessage::CoverApplied {
                    game_id,
                    path,
                    ok,
                    message,
                } => {
                    if ok {
                        let _ = self.db.set_cover(&game_id, &path);
                        self.disc_cache.invalidate(&game_id);
                        self.reload_data();
                        self.show_toast(message, OK_GLOW);
                    } else {
                        self.show_toast(message, CRIMSON_RIZE);
                    }
                }
                BgMessage::AutoCoverProgress {
                    game_id,
                    path,
                    done,
                    total,
                } => {
                    self.busy_label = Some(format!("BUSCANDO PORTADAS ({}/{})...", done, total));
                    if !path.is_empty() {
                        self.disc_cache.invalidate(&game_id);
                        self.reload_data();
                    }
                }
                BgMessage::AutoCoverFinished {
                    updated,
                    total,
                    error,
                } => {
                    self.cover_sync_active = false;
                    self.busy_label = None;
                    self.reload_data();
                    if let Some(err) = error {
                        self.show_toast(err, CRIMSON_RIZE);
                    } else if updated > 0 {
                        self.show_toast(
                            format!("PORTADAS DESCARGADAS: {}/{} DISCOS", updated, total),
                            OK_GLOW,
                        );
                    } else {
                        self.show_toast("NO SE ENCONTRARON PORTADAS NUEVAS", WARN_GLOW);
                    }
                }
                BgMessage::DialogPicked { target, path } => {
                    self.dialog_open = false;
                    let Some(p) = path else {
                        continue;
                    };
                    let p_str = p.to_string_lossy().to_string();
                    match target {
                        DialogTarget::AddRomDir(emu_id) => {
                            if let Ok(Some(mut emu)) = self.db.get_emulator(&emu_id) {
                                if !emu.rom_dirs.contains(&p_str) {
                                    emu.rom_dirs.push(p_str);
                                    let _ = self.db.save_emulator(&emu);
                                    self.reload_data();
                                    self.audio.play_select();
                                    self.show_toast(
                                        format!("CARPETA AÑADIDA A {} — ESCANEANDO ROMS...", emu.name.to_uppercase()),
                                        OK_GLOW,
                                    );
                                    self.trigger_sync_source("Emulador", Some(emu.id));
                                }
                            }
                        }
                        DialogTarget::GameLocalCover(gid) => match import_local_cover(&gid, &p) {
                            Ok(cached) => {
                                let _ = self.db.set_cover(&gid, &cached);
                                self.disc_cache.invalidate(&gid);
                                self.reload_data();
                                self.audio.play_select();
                                self.show_toast("PORTADA APLICADA AL DISCO", OK_GLOW);
                            }
                            Err(e) => self.show_toast(e, CRIMSON_RIZE),
                        },
                        DialogTarget::ManualExecutable => {
                            if self.manual_form.name.trim().is_empty() {
                                if let Some(s) = p.file_stem().and_then(|x| x.to_str()) {
                                    self.manual_form.name = s.to_string();
                                }
                            }
                            self.manual_form.executable = p_str;
                            if let Some(dir) = p.parent() {
                                self.manual_form.workdir = dir.to_string_lossy().to_string();
                            }
                        }
                        DialogTarget::ManualWorkdir => {
                            self.manual_form.workdir = p_str;
                        }
                        DialogTarget::ManualRom => {
                            if self.manual_form.name.trim().is_empty() {
                                if let Some(f) = p.file_name().and_then(|x| x.to_str()) {
                                    self.manual_form.name =
                                        crate::importers::emulators::clean_rom_title(f);
                                }
                            }
                            self.manual_form.rom_path = p_str;
                        }
                        DialogTarget::ManualCover => {
                            self.manual_form.cover_path = p_str;
                        }
                        DialogTarget::EditGameExecutable => {
                            if let ActiveModal::EditGame(g) = &mut self.modal {
                                g.executable = p_str;
                            }
                        }
                        DialogTarget::EditEmulatorExecutable => {
                            if let ActiveModal::EditEmulator { profile, .. } = &mut self.modal {
                                profile.executable = p_str;
                            }
                        }
                    }
                }
            }
        }
    }

    fn apply_window_mode(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.settings.fullscreen));
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(
            !self.settings.fullscreen && !self.settings.borderless_window,
        ));
    }

    fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        self.settings.fullscreen = !self.settings.fullscreen;
        self.apply_window_mode(ctx);
        let _ = self.db.save_settings(&self.settings);
        self.audio.play_select();
        self.show_toast(
            if self.settings.fullscreen {
                "PANTALLA COMPLETA SIN BORDES ACTIVADA (F11)"
            } else {
                "MODO VENTANA ACTIVADO (F11)"
            },
            PURPLE_LIGHT,
        );
    }

    fn handle_navigation_inputs(&mut self, ctx: &egui::Context) {
        // Global F11 / Alt+Enter borderless fullscreen shortcut!
        let toggle_fs = ctx.input(|i| {
            i.key_pressed(Key::F11) || (i.modifiers.alt && i.key_pressed(Key::Enter))
        });
        if toggle_fs {
            self.toggle_fullscreen(ctx);
        }

        let mut actions = self.gamepad.poll();
        let typing = ctx.wants_keyboard_input();

        if !typing {
            ctx.input(|i| {
                if i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::W) {
                    actions.push(PadAction::Up);
                }
                if i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::S) {
                    actions.push(PadAction::Down);
                }
                if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::A) {
                    actions.push(PadAction::Left);
                }
                if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::D) {
                    actions.push(PadAction::Right);
                }
                if i.key_pressed(Key::Enter) {
                    actions.push(PadAction::Confirm);
                }
                if i.key_pressed(Key::Escape) || i.key_pressed(Key::Backspace) {
                    actions.push(PadAction::Back);
                }
                if i.key_pressed(Key::F) {
                    actions.push(PadAction::Favorite);
                }
                if i.key_pressed(Key::I) || i.key_pressed(Key::X) {
                    actions.push(PadAction::Details);
                }
                if i.key_pressed(Key::Q) {
                    actions.push(PadAction::PrevTab);
                }
                if i.key_pressed(Key::E) {
                    actions.push(PadAction::NextTab);
                }
            });
        } else {
            ctx.input(|i| {
                if i.key_pressed(Key::Escape) {
                    actions.push(PadAction::Back);
                }
            });
        }

        for act in actions {
            if !matches!(self.modal, ActiveModal::None) {
                if act == PadAction::Back {
                    self.modal = ActiveModal::None;
                    self.audio.play_back();
                }
                continue;
            }

            match self.screen {
                Screen::Home => match act {
                    PadAction::Up => {
                        self.home_blade_idx = (self.home_blade_idx + 3) % 4;
                        self.audio.play_hover();
                    }
                    PadAction::Down => {
                        self.home_blade_idx = (self.home_blade_idx + 1) % 4;
                        self.audio.play_hover();
                    }
                    PadAction::Confirm | PadAction::Right => {
                        let target = match self.home_blade_idx {
                            0 => Screen::Library,
                            1 => Screen::Emulators,
                            2 => Screen::Sources,
                            _ => {
                                self.settings_sub = SettingsSub::Root;
                                Screen::Settings
                            }
                        };
                        self.navigate_to(target, true);
                    }
                    _ => {}
                },

                Screen::Library => {
                    let list = self.filtered_games();
                    let len = list.len();
                    if len > 0 && self.selected_game_idx >= len {
                        self.selected_game_idx = len - 1;
                    }
                    match act {
                        PadAction::Back => self.navigate_to(Screen::Home, false),
                        PadAction::Up => {
                            if len > 0 {
                                self.selected_game_idx = (self.selected_game_idx + len - 1) % len;
                                self.audio.play_hover();
                            }
                        }
                        PadAction::Down => {
                            if len > 0 {
                                self.selected_game_idx = (self.selected_game_idx + 1) % len;
                                self.audio.play_hover();
                            }
                        }
                        PadAction::Left | PadAction::PrevTab => {
                            let idx = LibraryFilter::ALL
                                .iter()
                                .position(|f| *f == self.filter)
                                .unwrap_or(0);
                            self.filter = LibraryFilter::ALL
                                [(idx + LibraryFilter::ALL.len() - 1) % LibraryFilter::ALL.len()];
                            self.selected_game_idx = 0;
                            self.audio.play_hover();
                        }
                        PadAction::Right | PadAction::NextTab => {
                            let idx = LibraryFilter::ALL
                                .iter()
                                .position(|f| *f == self.filter)
                                .unwrap_or(0);
                            self.filter = LibraryFilter::ALL[(idx + 1) % LibraryFilter::ALL.len()];
                            self.selected_game_idx = 0;
                            self.audio.play_hover();
                        }
                        PadAction::Confirm => {
                            if let Some(g) = list.get(self.selected_game_idx) {
                                self.trigger_launch(g, ctx);
                            }
                        }
                        PadAction::Details => {
                            if let Some(g) = list.get(self.selected_game_idx) {
                                self.open_game_detail(g);
                            }
                        }
                        PadAction::Favorite => {
                            if let Some(g) = list.get(self.selected_game_idx) {
                                if let Ok(fav) = self.db.toggle_favorite(&g.id) {
                                    self.reload_data();
                                    self.audio.play_select();
                                    self.show_toast(
                                        if fav {
                                            format!("★ {} EN FAVORITOS", g.name.to_uppercase())
                                        } else {
                                            format!("{} QUITADO DE FAVORITOS", g.name.to_uppercase())
                                        },
                                        PURPLE_LIGHT,
                                    );
                                }
                            }
                        }
                    }
                }

                Screen::GameDetail => match act {
                    PadAction::Back => self.navigate_to(Screen::Library, false),
                    PadAction::Up => {
                        self.detail_btn_idx = (self.detail_btn_idx + 5) % 6;
                        self.audio.play_hover();
                    }
                    PadAction::Down => {
                        self.detail_btn_idx = (self.detail_btn_idx + 1) % 6;
                        self.audio.play_hover();
                    }
                    PadAction::Confirm => {
                        if let Some(g) = self
                            .detail_game_id
                            .as_ref()
                            .and_then(|id| self.games.iter().find(|x| &x.id == id))
                            .cloned()
                        {
                            self.execute_detail_action(&g, self.detail_btn_idx, ctx);
                        }
                    }
                    _ => {}
                },

                Screen::Emulators => {
                    let list = self.filtered_emulators();
                    let len = list.len();
                    if len > 0 && self.selected_emu_idx >= len {
                        self.selected_emu_idx = len - 1;
                    }
                    match act {
                        PadAction::Back => self.navigate_to(Screen::Home, false),
                        PadAction::Up => {
                            if len > 0 {
                                self.selected_emu_idx = (self.selected_emu_idx + len - 1) % len;
                                self.audio.play_hover();
                            }
                        }
                        PadAction::Down => {
                            if len > 0 {
                                self.selected_emu_idx = (self.selected_emu_idx + 1) % len;
                                self.audio.play_hover();
                            }
                        }
                        PadAction::Left | PadAction::PrevTab => {
                            self.emu_family_idx =
                                (self.emu_family_idx + EMU_FAMILIES.len() - 1) % EMU_FAMILIES.len();
                            self.selected_emu_idx = 0;
                            self.audio.play_hover();
                        }
                        PadAction::Right | PadAction::NextTab => {
                            self.emu_family_idx = (self.emu_family_idx + 1) % EMU_FAMILIES.len();
                            self.selected_emu_idx = 0;
                            self.audio.play_hover();
                        }
                        PadAction::Confirm => {
                            if let Some(emu) = list.get(self.selected_emu_idx) {
                                self.audio.play_select();
                                self.trigger_sync_source("Emulador", Some(emu.id.clone()));
                            }
                        }
                        _ => {}
                    }
                }

                Screen::Sources => match act {
                    PadAction::Back => self.navigate_to(Screen::Home, false),
                    PadAction::Up => {
                        self.selected_source_idx = (self.selected_source_idx + 5) % 6;
                        self.audio.play_hover();
                    }
                    PadAction::Down => {
                        self.selected_source_idx = (self.selected_source_idx + 1) % 6;
                        self.audio.play_hover();
                    }
                    PadAction::Confirm => {
                        self.execute_source_action(self.selected_source_idx);
                    }
                    _ => {}
                },

                Screen::Settings => match act {
                    PadAction::Back => {
                        if self.settings_sub != SettingsSub::Root {
                            self.settings_sub = SettingsSub::Root;
                            self.audio.play_back();
                        } else {
                            self.navigate_to(Screen::Home, false);
                        }
                    }
                    PadAction::Up if self.settings_sub == SettingsSub::Root => {
                        self.selected_setting_idx = (self.selected_setting_idx + 4) % 5;
                        self.audio.play_hover();
                    }
                    PadAction::Down if self.settings_sub == SettingsSub::Root => {
                        self.selected_setting_idx = (self.selected_setting_idx + 1) % 5;
                        self.audio.play_hover();
                    }
                    PadAction::Confirm if self.settings_sub == SettingsSub::Root => {
                        self.settings_sub = match self.selected_setting_idx {
                            0 => SettingsSub::Audio,
                            1 => SettingsSub::VideoCrt,
                            2 => SettingsSub::Covers,
                            3 => SettingsSub::Library,
                            _ => SettingsSub::SystemInfo,
                        };
                        self.audio.play_select();
                    }
                    _ => {}
                },
            }
        }
    }

    // ═══════════════════════════════════════════════════════════════════════
    // SCREEN 1: HOME — Faithful 2001 Original Xbox Dashboard (Frames 00:20, 01:07)
    // ═══════════════════════════════════════════════════════════════════════

    fn draw_home_screen(&mut self, ui: &mut Ui, viewport: Rect, time: f64) {
        let orb_r = (viewport.height() * 0.30).clamp(132.0, 215.0);
        // Anchor left Rize cleanly at bottom-left/left-center so she mirrors the right-side Y2K Rize wallpaper
        // naturally with zero circle behind her, leaving the central dark space for the 4 curved Xbox blades!
        let orb_center = Pos2::new(
            viewport.left() + viewport.width() * 0.19,
            viewport.center().y + viewport.height() * 0.04,
        );

        draw_rize_xbox_orb(
            ui.painter(),
            orb_center,
            orb_r,
            self.rize_texture.as_ref().map(|t| t.id()),
            time,
            self.settings.rize_glitch_intensity,
        );

        let labels = ["BIBLIOTECA", "EMULADORES", "FUENTES", "AJUSTES"];
        let (clicked, hovered) =
            draw_xbox_home_blades(ui, orb_center, orb_r, &labels, self.home_blade_idx, time);

        if hovered != self.last_hovered_blade {
            if let Some(h) = hovered {
                self.home_blade_idx = h;
                self.audio.play_hover();
            }
            self.last_hovered_blade = hovered;
        }

        if let Some(idx) = clicked {
            self.home_blade_idx = idx;
            let target = match idx {
                0 => Screen::Library,
                1 => Screen::Emulators,
                2 => Screen::Sources,
                _ => {
                    self.settings_sub = SettingsSub::Root;
                    Screen::Settings
                }
            };
            self.navigate_to(target, true);
        }

        // Authentic minimal Xbox footer: ONLY (A) SELECCIONAR on Home screen (exact match to 00:20!)
        let (_, select_clicked, _, _) =
            draw_xbox_footer(ui, viewport, false, Some("SELECCIONAR"), None, None);
        if select_clicked {
            let target = match self.home_blade_idx {
                0 => Screen::Library,
                1 => Screen::Emulators,
                2 => Screen::Sources,
                _ => {
                    self.settings_sub = SettingsSub::Root;
                    Screen::Settings
                }
            };
            self.navigate_to(target, true);
        }
    }

    // ═══════════════════════════════════════════════════════════════════════
    // SCREEN 2: BIBLIOTECA — Faithful Xbox "MEMORY / HARD DISK" (Frames 00:25–01:00)
    // ═══════════════════════════════════════════════════════════════════════

    fn draw_library_screen(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        viewport: Rect,
        time: f64,
    ) {
        let painter = ui.painter().clone();
        let games = self.filtered_games();
        if !games.is_empty() && self.selected_game_idx >= games.len() {
            self.selected_game_idx = games.len() - 1;
        }
        let selected_game = games.get(self.selected_game_idx).cloned();

        // 1. TOP CHAMFERED HEADER PLAQUE ("TOTAL: X DISCOS // GDISKS HARD DISK" — exact match to 00:25!)
        let hdr_w = (viewport.width() * 0.56).clamp(440.0, 660.0);
        let hdr_rect = Rect::from_min_size(
            Pos2::new(viewport.center().x - hdr_w * 0.42, viewport.top() + 26.0),
            Vec2::new(hdr_w, 72.0),
        );
        painter.add(Shape::convex_polygon(
            chamfer_poly(hdr_rect, 24.0, 24.0, 10.0, 10.0),
            GLASS_PANEL,
            Stroke::new(1.8_f32, GLASS_BORDER),
        ));
        painter.text(
            Pos2::new(hdr_rect.center().x, hdr_rect.top() + 18.0),
            Align2::CENTER_CENTER,
            format!(
                "TOTAL: {} DISCOS   •   FILTRO: {}",
                games.len(),
                self.filter.label()
            ),
            FontId::monospace(12.0),
            TEXT_SOFT,
        );
        painter.text(
            Pos2::new(hdr_rect.center().x, hdr_rect.top() + 46.0),
            Align2::CENTER_CENTER,
            "OPTIX  HARD  DISK",
            FontId::monospace(21.0),
            PURPLE_LIGHT,
        );
        // Decorative Xbox circuit wire dangling below left edge of header plaque (exact detail from 00:25!)
        painter.add(Shape::line(
            vec![
                Pos2::new(hdr_rect.left() + 36.0, hdr_rect.bottom()),
                Pos2::new(hdr_rect.left() + 14.0, hdr_rect.bottom() + 24.0),
                Pos2::new(hdr_rect.left() + 14.0, hdr_rect.bottom() + 58.0),
            ],
            Stroke::new(1.4_f32, WIRE_TENDRIL),
        ));

        // 2. LEFT FLOATING CIRCUIT-WIRED INFO CALLOUT BOX (exact match to 00:25–00:57!)
        let left_w = (viewport.width() * 0.27).clamp(240.0, 340.0);
        let info_rect = Rect::from_min_size(
            Pos2::new(viewport.left() + 38.0, viewport.center().y - 125.0),
            Vec2::new(left_w, 265.0),
        );
        draw_xbox_panel(&painter, info_rect, None, None);

        // Organic wire connecting Info Box to the active Disc Orb on the right (exact 00:35 circuit feel!)
        let active_disc_anchor = Pos2::new(info_rect.right() + 72.0, viewport.center().y - 60.0);
        painter.add(Shape::line(
            vec![
                Pos2::new(info_rect.right(), info_rect.top() + 48.0),
                Pos2::new(info_rect.right() + 28.0, info_rect.top() + 48.0),
                active_disc_anchor,
            ],
            Stroke::new(1.5_f32, WIRE_TENDRIL),
        ));

        // Inside the Left Info Box: Selected Game Metadata + Filter Chips + Search
        let mut launch_now: Option<Game> = None;
        let mut open_detail: Option<Game> = None;
        let mut toggle_fav_id: Option<String> = None;

        ui.scope_builder(egui::UiBuilder::new().max_rect(info_rect.shrink(16.0)), |ui| {
            if let Some(g) = &selected_game {
                ui.label(
                    RichText::new(&g.name)
                        .font(FontId::proportional(17.5))
                        .color(Color32::WHITE),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{}  •  {}",
                        g.source.to_uppercase(),
                        g.platform
                    ))
                    .font(FontId::monospace(11.5))
                    .color(source_badge_color(&g.source)),
                );
                ui.label(
                    RichText::new(format!(
                        "{} sesiones\n{} jugados",
                        g.play_count,
                        format_playtime(g.play_time_sec)
                    ))
                    .font(FontId::monospace(12.0))
                    .color(TEXT_SOFT),
                );
            } else {
                ui.label(
                    RichText::new("SIN DISCOS")
                        .font(FontId::monospace(15.0))
                        .color(PURPLE_LIGHT),
                );
                ui.label(
                    RichText::new("Sincroniza Steam/Lutris o añade ROMs y juegos desde FUENTES.")
                        .color(TEXT_MUTED),
                );
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            // Compact inline search + filter selector right inside the Xbox info panel
            ui.add(
                TextEdit::singleline(&mut self.search_query)
                    .hint_text("Buscar disco...")
                    .desired_width(ui.available_width()),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for f in LibraryFilter::ALL {
                    let act = self.filter == f;
                    let btn = egui::Button::new(
                        RichText::new(f.label())
                            .font(FontId::monospace(10.0))
                            .color(if act { SELECT_TEXT } else { TEXT_SOFT }),
                    )
                    .fill(if act {
                        SELECT_BAR_FILL
                    } else {
                        Color32::from_rgba_unmultiplied(32, 10, 62, 180)
                    });
                    if ui.add(btn).clicked() {
                        self.filter = f;
                        self.selected_game_idx = 0;
                        self.audio.play_hover();
                    }
                }
            });
        });

        // 3. RIGHT-SIDE CURVED ORIGINAL-XBOX ARC WHEEL OF GIANT SPINNING OPTICAL GDISKS!
        let list_left = info_rect.right() + 26.0;
        let list_rect = Rect::from_min_max(
            Pos2::new(list_left, hdr_rect.bottom() + 18.0),
            Pos2::new(viewport.right() - 36.0, viewport.bottom() - 78.0),
        );

        if games.is_empty() {
            draw_xbox_panel(&painter, list_rect, Some("DISCO VACÍO"), None);
            let btn_rect = Rect::from_center_size(list_rect.center(), Vec2::new(230.0, 40.0));
            if draw_xbox_button(ui, btn_rect, "empty_sync_btn", "⟳ SINCRONIZAR FUENTES", true).clicked()
            {
                self.trigger_sync_all();
            }
        } else {
            // Smooth mouse wheel scrolling along the curved Xbox disc arc!
            if matches!(self.modal, ActiveModal::None) {
                let scroll_y = ctx.input(|i| i.smooth_scroll_delta.y);
                if scroll_y.abs() > 0.1 {
                    self.wheel_accum += scroll_y;
                    let step_thresh = 28.0_f32;
                    if self.wheel_accum <= -step_thresh {
                        self.wheel_accum = 0.0;
                        if self.selected_game_idx + 1 < games.len() {
                            self.selected_game_idx += 1;
                            self.audio.play_hover();
                        }
                    } else if self.wheel_accum >= step_thresh {
                        self.wheel_accum = 0.0;
                        if self.selected_game_idx > 0 {
                            self.selected_game_idx -= 1;
                            self.audio.play_hover();
                        }
                    }
                } else {
                    self.wheel_accum *= 0.85;
                }
            }

            // Smooth spring glide along the curved arc
            let target_scroll = self.selected_game_idx as f32;
            self.library_arc_scroll += (target_scroll - self.library_arc_scroll) * 0.18;
            if (target_scroll - self.library_arc_scroll).abs() < 0.002 {
                self.library_arc_scroll = target_scroll;
            }

            let arc_cy = list_rect.center().y;
            let arc_ry = (list_rect.height() * 0.50).clamp(210.0, 340.0);
            let apex_x = list_rect.left() + 106.0;
            let curve_bulge = (list_rect.width() * 0.24).clamp(110.0, 195.0);

            // Draw glowing curved Original-Xbox orbital track rail (`(` sweeping gracefully!)
            let mut rail_pts = Vec::with_capacity(42);
            for s in 0..=40 {
                let a = -1.25 + (s as f32 / 40.0) * 2.50;
                let rx = apex_x + (1.0 - a.cos()) * curve_bulge;
                let ry = arc_cy + a.sin() * arc_ry;
                rail_pts.push(Pos2::new(rx, ry));
            }
            ui.painter().add(Shape::line(
                rail_pts.clone(),
                Stroke::new(5.5_f32, Color32::from_rgba_unmultiplied(156, 68, 245, 42)),
            ));
            ui.painter().add(Shape::line(
                rail_pts,
                Stroke::new(1.5_f32, WIRE_TENDRIL),
            ));

            // Collect visible discs around current scroll position and depth-sort (far first, active center last!)
            let center_i = self.library_arc_scroll.round() as isize;
            let mut visible: Vec<(usize, f32)> = Vec::new();
            for offset in -3isize..=3isize {
                let gi = center_i + offset;
                if gi >= 0 && (gi as usize) < games.len() {
                    let idx = gi as usize;
                    let delta = idx as f32 - self.library_arc_scroll;
                    if delta.abs() <= 2.75 {
                        visible.push((idx, delta));
                    }
                }
            }
            visible.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap_or(std::cmp::Ordering::Equal));

            // Draw curved connector filaments between consecutive visible discs
            for idx in 0..games.len().saturating_sub(1) {
                let d0 = idx as f32 - self.library_arc_scroll;
                let d1 = (idx + 1) as f32 - self.library_arc_scroll;
                if d0.abs() <= 2.4 && d1.abs() <= 2.4 {
                    let a0 = d0 * 0.46;
                    let a1 = d1 * 0.46;
                    let p0 = Pos2::new(apex_x + (1.0 - a0.cos()) * curve_bulge, arc_cy + a0.sin() * arc_ry);
                    let p1 = Pos2::new(apex_x + (1.0 - a1.cos()) * curve_bulge, arc_cy + a1.sin() * arc_ry);
                    ui.painter().line_segment(
                        [p0, p1],
                        Stroke::new(1.8_f32, Color32::from_rgba_unmultiplied(198, 122, 255, 115)),
                    );
                }
            }

            // Paint each game along the sweeping curved Original Xbox arc!
            for (idx, delta) in visible {
                let game = &games[idx];
                let abs_d = delta.abs();
                let is_sel = idx == self.selected_game_idx;
                let focus_t = (1.0 - abs_d).clamp(0.0, 1.0); // 1.0 at apex, 0.0 at neighbors

                let angle = delta * 0.46;
                let disc_x = apex_x + (1.0 - angle.cos()) * curve_bulge;
                let disc_y = arc_cy + angle.sin() * arc_ry;
                let disc_center = Pos2::new(disc_x, disc_y);

                // Giant spinning Gdisk at center apex (188px diameter!), tapering smoothly along the curve!
                let disc_r = 94.0 * (1.0 - abs_d * 0.24).clamp(0.42, 1.0);
                let depth_alpha = (1.0 - abs_d * 0.28).clamp(0.24, 1.0);

                // Beveled Xbox container bar attached to the right of the curved disc
                let bar_h = 152.0 * focus_t + 68.0 * (1.0 - focus_t);
                let bar_left = disc_x + disc_r * 0.56;
                let bar_right = (list_rect.right() - abs_d * 18.0).max(bar_left + 210.0);
                let bar_rect = Rect::from_min_max(
                    Pos2::new(bar_left, disc_y - bar_h * 0.5),
                    Pos2::new(bar_right, disc_y + bar_h * 0.5),
                );
                let hit_rect = Rect::from_min_max(
                    Pos2::new(disc_x - disc_r, bar_rect.top().min(disc_y - disc_r)),
                    Pos2::new(bar_rect.right(), bar_rect.bottom().max(disc_y + disc_r)),
                );
                let row_resp = ui.interact(hit_rect, ui.id().with(("curved_disc_slot", &game.id)), Sense::click());
                let hov = row_resp.hovered();

                let bar_poly = chamfer_poly(bar_rect, 4.0, 20.0, 18.0, 4.0);
                if is_sel && focus_t > 0.45 {
                    ui.painter().add(Shape::convex_polygon(
                        bar_poly,
                        Color32::from_rgba_unmultiplied(44, 14, 88, 224),
                        Stroke::new(1.8_f32, GLASS_BORDER),
                    ));
                    // Blazing top title strip
                    let title_bar = Rect::from_min_max(
                        Pos2::new(bar_rect.left(), bar_rect.top()),
                        Pos2::new(bar_rect.right() - 6.0, bar_rect.top() + 34.0),
                    );
                    ui.painter().add(Shape::convex_polygon(
                        chamfer_poly(title_bar, 2.0, 14.0, 2.0, 2.0),
                        SELECT_BAR_FILL,
                        Stroke::new(1.4_f32, SELECT_BAR_RIM),
                    ));
                    ui.painter().rect_filled(
                        Rect::from_min_max(
                            title_bar.min,
                            Pos2::new(title_bar.right() - 12.0, title_bar.top() + 15.0),
                        ),
                        2.0_f32,
                        SELECT_BAR_GLOSS,
                    );
                    ui.painter().text(
                        Pos2::new(title_bar.left() + 48.0, title_bar.center().y),
                        Align2::LEFT_CENTER,
                        &game.name,
                        FontId::monospace(16.0),
                        SELECT_TEXT,
                    );

                    // Circular Xbox action medallions inside the focused curved blade
                    let is_running_now = self.running.is_game_busy(&game.id);
                    let orb_y = bar_rect.top() + 86.0;
                    let start_x = bar_rect.left() + 76.0;
                    let actions = [
                        (
                            if is_running_now { "●" } else { "▶" },
                            if is_running_now { "ACTIVO" } else { "JUGAR" },
                            if is_running_now { OK_GLOW } else { PURPLE_ELECTRIC },
                        ),
                        (if game.favorite { "★" } else { "☆" }, "FAV", CRIMSON_RIZE),
                        ("⚙", "DETALLES", Color32::from_rgb(138, 198, 255)),
                    ];
                    for (ai, (sym, cap, col)) in actions.iter().enumerate() {
                        let c = Pos2::new(start_x + ai as f32 * 92.0, orb_y);
                        let hit = Rect::from_center_size(c, Vec2::splat(60.0));
                        let aresp = ui.interact(
                            hit,
                            ui.id().with(("arc_orb_act", &game.id, ai)),
                            Sense::click(),
                        );
                        let ahov = aresp.hovered();
                        ui.painter().circle_filled(
                            c,
                            if ahov { 27.0 } else { 24.0 },
                            Color32::from_rgba_unmultiplied(18, 6, 36, 234),
                        );
                        ui.painter().circle_filled(
                            c,
                            19.0,
                            Color32::from_rgba_unmultiplied(
                                col.r(),
                                col.g(),
                                col.b(),
                                if ahov { 170 } else { 95 },
                            ),
                        );
                        ui.painter().circle_stroke(
                            c,
                            if ahov { 27.0 } else { 24.0 },
                            Stroke::new(
                                if ahov { 2.2_f32 } else { 1.4_f32 },
                                if ahov { Color32::WHITE } else { *col },
                            ),
                        );
                        ui.painter().text(
                            c,
                            Align2::CENTER_CENTER,
                            *sym,
                            FontId::proportional(18.0),
                            Color32::WHITE,
                        );
                        ui.painter().text(
                            Pos2::new(c.x, c.y + 36.0),
                            Align2::CENTER_CENTER,
                            *cap,
                            FontId::monospace(10.0),
                            if ahov { Color32::WHITE } else { TEXT_SOFT },
                        );
                        if aresp.clicked() {
                            match ai {
                                0 => launch_now = Some(game.clone()),
                                1 => toggle_fav_id = Some(game.id.clone()),
                                _ => open_detail = Some(game.clone()),
                            }
                        }
                    }

                    ui.painter().text(
                        Pos2::new(bar_rect.right() - 22.0, orb_y - 8.0),
                        Align2::RIGHT_CENTER,
                        &game.platform,
                        FontId::monospace(13.0),
                        source_badge_color(&game.source),
                    );
                    ui.painter().text(
                        Pos2::new(bar_rect.right() - 22.0, orb_y + 12.0),
                        Align2::RIGHT_CENTER,
                        format_playtime(game.play_time_sec),
                        FontId::monospace(11.0),
                        TEXT_MUTED,
                    );
                } else {
                    let bg_a = ((if hov { 185.0 } else { 150.0 }) * depth_alpha) as u8;
                    let stroke_a = ((if hov { 195.0 } else { 120.0 }) * depth_alpha) as u8;
                    ui.painter().add(Shape::convex_polygon(
                        bar_poly,
                        Color32::from_rgba_unmultiplied(36, 12, 72, bg_a),
                        Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(166, 92, 255, stroke_a)),
                    ));
                    let txt_a = (240.0 * depth_alpha) as u8;
                    let sub_a = (185.0 * depth_alpha) as u8;
                    ui.painter().text(
                        Pos2::new(bar_rect.left() + 40.0, bar_rect.center().y - 10.0),
                        Align2::LEFT_CENTER,
                        &game.name,
                        FontId::monospace(14.5),
                        Color32::from_rgba_unmultiplied(242, 232, 255, txt_a),
                    );
                    ui.painter().text(
                        Pos2::new(bar_rect.left() + 40.0, bar_rect.center().y + 10.0),
                        Align2::LEFT_CENTER,
                        format!("{}  •  {}", game.source.to_uppercase(), game.platform),
                        FontId::monospace(10.5),
                        Color32::from_rgba_unmultiplied(168, 136, 212, sub_a),
                    );
                }

                // Giant Spinning Optical Gdisk positioned on the curve!
                let is_launching = self
                    .launching_game_id
                    .as_deref()
                    .map(|id| id == game.id)
                    .unwrap_or(false)
                    && self
                        .launch_spin_until
                        .map(|u| Instant::now() < u)
                        .unwrap_or(false);
                let spin = if is_launching {
                    time as f32 * 14.0
                } else if is_sel {
                    time as f32 * 1.15
                } else if hov {
                    time as f32 * 1.75
                } else {
                    idx as f32 * 0.45
                };
                let disc_tex = self.disc_cache.get_disc_texture(ctx, game);
                let tint = if is_sel || hov {
                    Color32::WHITE
                } else {
                    Color32::from_rgba_unmultiplied(208, 190, 236, (235.0 * depth_alpha) as u8)
                };
                draw_spinning_disc(
                    ui.painter(),
                    disc_tex,
                    disc_center,
                    disc_r,
                    spin,
                    is_sel,
                    game.favorite,
                    tint,
                );

                if row_resp.double_clicked() {
                    self.selected_game_idx = idx;
                    launch_now = Some(game.clone());
                } else if row_resp.clicked() {
                    if is_sel {
                        launch_now = Some(game.clone());
                    } else {
                        self.selected_game_idx = idx;
                        self.audio.play_hover();
                    }
                }
                if row_resp.secondary_clicked() {
                    self.selected_game_idx = idx;
                    open_detail = Some(game.clone());
                }
            }

            // Subtle scroll position indicator at far right edge of the curved arc
            if games.len() > 1 {
                let frac = self.library_arc_scroll / (games.len() - 1) as f32;
                let track_top = list_rect.top() + 34.0;
                let track_bot = list_rect.bottom() - 34.0;
                let tx = list_rect.right() + 14.0;
                ui.painter().line_segment(
                    [Pos2::new(tx, track_top), Pos2::new(tx, track_bot)],
                    Stroke::new(2.0_f32, GLASS_BORDER_DIM),
                );
                let knob_y = track_top + frac.clamp(0.0, 1.0) * (track_bot - track_top);
                ui.painter().circle_filled(Pos2::new(tx, knob_y), 5.0, PURPLE_LIGHT);
            }
        }

        // Authentic bottom console footer (B VOLVER | X DETALLES | Y FAVORITO | A JUGAR)
        let (back, select, x_btn, y_btn) = draw_xbox_footer(
            ui,
            viewport,
            true,
            selected_game.as_ref().map(|_| "JUGAR"),
            selected_game.as_ref().map(|_| "DETALLES"),
            selected_game.as_ref().map(|_| "FAVORITO"),
        );

        if back {
            self.navigate_to(Screen::Home, false);
        }
        if select {
            if let Some(g) = &selected_game {
                launch_now = Some(g.clone());
            }
        }
        if x_btn {
            if let Some(g) = &selected_game {
                open_detail = Some(g.clone());
            }
        }
        if y_btn {
            if let Some(g) = &selected_game {
                toggle_fav_id = Some(g.id.clone());
            }
        }

        if let Some(id) = toggle_fav_id {
            if let Ok(fav) = self.db.toggle_favorite(&id) {
                self.reload_data();
                self.audio.play_select();
                self.show_toast(
                    if fav {
                        "★ AÑADIDO A FAVORITOS"
                    } else {
                        "QUITADO DE FAVORITOS"
                    },
                    PURPLE_LIGHT,
                );
            }
        }
        if let Some(g) = open_detail {
            self.open_game_detail(&g);
        }
        if let Some(g) = launch_now {
            self.trigger_launch(&g, ctx);
        }
    }

    // ═══════════════════════════════════════════════════════════════════════
    // SCREEN 2B: GAME DETAIL — Faithful Frame 01:02 (Action buttons left + Giant Disc Orb right!)
    // ═══════════════════════════════════════════════════════════════════════

    fn execute_detail_action(&mut self, game: &Game, idx: usize, ctx: &egui::Context) {
        match idx {
            0 => self.trigger_launch(game, ctx),
            1 => {
                self.cover_query = game.name.clone();
                self.cover_results.clear();
                self.cover_searching = false;
                self.modal = ActiveModal::CoverSearch(game.clone());
                self.audio.play_select();
            }
            2 => {
                self.open_picker(
                    "Elegir portada para el disco",
                    DialogKind::ImageFile,
                    DialogTarget::GameLocalCover(game.id.clone()),
                );
            }
            3 => {
                self.modal = ActiveModal::EditGame(game.clone());
                self.audio.play_select();
            }
            4 => {
                if let Ok(fav) = self.db.toggle_favorite(&game.id) {
                    self.reload_data();
                    self.audio.play_select();
                    self.show_toast(
                        if fav { "★ FAVORITO ACTIVADO" } else { "FAVORITO DESACTIVADO" },
                        PURPLE_LIGHT,
                    );
                }
            }
            _ => {
                let _ = self.db.delete_game(&game.id);
                self.disc_cache.invalidate(&game.id);
                self.reload_data();
                self.show_toast("DISCO ELIMINADO", WARN_GLOW);
                self.navigate_to(Screen::Library, false);
            }
        }
    }

    fn draw_game_detail_screen(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        viewport: Rect,
        time: f64,
    ) {
        let Some(game) = self
            .detail_game_id
            .as_ref()
            .and_then(|id| self.games.iter().find(|g| &g.id == id))
            .cloned()
        else {
            self.navigate_to(Screen::Library, false);
            return;
        };

        let painter = ui.painter().clone();
        // Right giant spinning disc inside translucent Xbox Orb (exact frame 01:02 layout — extra large!)
        let orb_r = (viewport.height() * 0.27).clamp(150.0, 215.0);
        let orb_center = Pos2::new(viewport.center().x + 195.0, viewport.center().y - 54.0);
        draw_translucent_orb_shell(&painter, orb_center, orb_r, time, PURPLE_CORE);
        let disc_tex = self.disc_cache.get_disc_texture(ctx, &game);
        draw_spinning_disc(
            &painter,
            disc_tex,
            orb_center,
            orb_r * 0.88,
            time as f32 * 1.15,
            true,
            game.favorite,
            Color32::WHITE,
        );

        // Left action panel (matches 01:02 beveled action menu)
        let panel_rect = Rect::from_min_size(
            Pos2::new(viewport.center().x - 355.0, viewport.center().y - 210.0),
            Vec2::new(340.0, 315.0),
        );
        draw_xbox_panel(&painter, panel_rect, Some("ACCIONES DEL DISCO"), None);

        let action_labels = [
            if self.running.is_game_busy(&game.id) {
                "● EN EJECUCIÓN"
            } else {
                "JUGAR AHORA"
            },
            "BUSCAR PORTADA ONLINE",
            "CARGAR PORTADA LOCAL",
            "EDITAR PROPIEDADES",
            if game.favorite {
                "QUITAR DE FAVORITOS"
            } else {
                "MARCAR FAVORITO"
            },
            "ELIMINAR DE BIBLIOTECA",
        ];

        let mut trigger_idx: Option<usize> = None;
        for (i, lbl) in action_labels.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(panel_rect.left() + 20.0, panel_rect.top() + 54.0 + i as f32 * 40.0),
                Vec2::new(panel_rect.width() - 40.0, 33.0),
            );
            let resp = draw_xbox_menu_row(
                ui,
                r,
                ("detail_act", i),
                lbl,
                None,
                self.detail_btn_idx == i,
                time,
            );
            if resp.hovered() && self.detail_btn_idx != i {
                self.detail_btn_idx = i;
                self.audio.play_hover();
            }
            if resp.clicked() {
                self.detail_btn_idx = i;
                trigger_idx = Some(i);
            }
        }

        // Bottom info plaque directly under the orb & actions (exact frame 01:02!)
        let info_rect = Rect::from_min_size(
            Pos2::new(viewport.center().x - 240.0, viewport.center().y + 126.0),
            Vec2::new(560.0, 126.0),
        );
        draw_xbox_panel(&painter, info_rect, None, None);
        painter.text(
            Pos2::new(info_rect.left() + 24.0, info_rect.top() + 28.0),
            Align2::LEFT_CENTER,
            &game.name,
            FontId::monospace(17.0),
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(info_rect.left() + 24.0, info_rect.top() + 56.0),
            Align2::LEFT_CENTER,
            format!(
                "ORIGEN: {}   •   PLATAFORMA: {}   •   SESIONES: {} ({})",
                game.source.to_uppercase(),
                game.platform,
                game.play_count,
                format_playtime(game.play_time_sec)
            ),
            FontId::monospace(11.5),
            TEXT_SOFT,
        );
        let target_cmd = if !game.launch_uri.is_empty() {
            game.launch_uri.clone()
        } else if !game.rom_path.is_empty() {
            game.rom_path.clone()
        } else {
            game.executable.clone()
        };
        let short_cmd: String = target_cmd.chars().take(64).collect();
        painter.text(
            Pos2::new(info_rect.left() + 24.0, info_rect.top() + 86.0),
            Align2::LEFT_CENTER,
            format!("RUTA: {}", short_cmd),
            FontId::monospace(10.5),
            TEXT_MUTED,
        );

        let (back, select, _, _) =
            draw_xbox_footer(ui, viewport, true, Some("SELECCIONAR"), None, None);
        if back {
            self.navigate_to(Screen::Library, false);
        }
        if select {
            trigger_idx = Some(self.detail_btn_idx);
        }
        if let Some(idx) = trigger_idx {
            self.execute_detail_action(&game, idx, ctx);
        }
    }

    // ═══════════════════════════════════════════════════════════════════════
    // SCREEN 3: EMULADORES — Faithful Xbox "MUSIC / AUDIO CD" (Frames 01:10–01:40)
    // ═══════════════════════════════════════════════════════════════════════

    fn draw_emulators_screen(&mut self, ui: &mut Ui, viewport: Rect, time: f64) {
        let painter = ui.painter().clone();
        let emus = self.filtered_emulators();
        if !emus.is_empty() && self.selected_emu_idx >= emus.len() {
            self.selected_emu_idx = emus.len() - 1;
        }
        let selected_emu = emus.get(self.selected_emu_idx).cloned();

        // 1. RIGHT-SIDE GIANT FLOATING TRANSLUCENT ORB WITH SPINNING OPTICAL CD (exact match to 01:10 & 01:40!)
        let orb_r = (viewport.height() * 0.27).clamp(142.0, 204.0);
        let orb_center = Pos2::new(viewport.right() - orb_r - 110.0, viewport.center().y - 42.0);
        draw_translucent_orb_shell(&painter, orb_center, orb_r, time, PURPLE_ELECTRIC);

        if let Some(disc_tex) = &self.plain_disc_texture {
            draw_spinning_disc(
                &painter,
                disc_tex.id(),
                orb_center,
                orb_r * 0.82,
                time as f32 * 0.95,
                true,
                false,
                Color32::WHITE,
            );
        }

        // Overlapping bottom-right angled metadata callout box (exact "AUDIO CD / 0 Tracks" box in 01:10 & 01:40!)
        let callout = Rect::from_min_size(
            Pos2::new(orb_center.x - orb_r * 0.48, orb_center.y + orb_r * 0.46),
            Vec2::new(330.0, 146.0),
        );
        draw_xbox_panel(&painter, callout, None, None);
        if let Some(e) = &selected_emu {
            painter.text(
                Pos2::new(callout.left() + 20.0, callout.top() + 26.0),
                Align2::LEFT_CENTER,
                format!("{}  //  {}", e.name.to_uppercase(), e.platform.to_uppercase()),
                FontId::monospace(13.0),
                PURPLE_LIGHT,
            );
            painter.text(
                Pos2::new(callout.left() + 20.0, callout.top() + 50.0),
                Align2::LEFT_CENTER,
                if e.installed {
                    format!("ESTADO: DETECTADO ({})", e.resolved_command)
                } else {
                    format!("CMD: {} (NO DETECTADO)", e.executable)
                },
                FontId::monospace(10.5),
                if e.installed { OK_GLOW } else { WARN_GLOW },
            );
            painter.text(
                Pos2::new(callout.left() + 20.0, callout.top() + 74.0),
                Align2::LEFT_CENTER,
                format!("CARPETAS ROMS: {}", e.rom_dirs.len()),
                FontId::monospace(11.0),
                TEXT_BRIGHT,
            );
            let dirs_preview = if e.rom_dirs.is_empty() {
                "Pulsa [+ CARPETA] para asignar tus ROMs".to_string()
            } else {
                e.rom_dirs[0].chars().take(38).collect()
            };
            painter.text(
                Pos2::new(callout.left() + 20.0, callout.top() + 96.0),
                Align2::LEFT_CENTER,
                dirs_preview,
                FontId::monospace(10.0),
                TEXT_SOFT,
            );
            let exts: String = e.extensions.join(" ").chars().take(40).collect();
            painter.text(
                Pos2::new(callout.left() + 20.0, callout.top() + 118.0),
                Align2::LEFT_CENTER,
                format!("EXT: {}", exts),
                FontId::monospace(9.8),
                TEXT_MUTED,
            );
        }

        // 2. LEFT-SIDE CHAMFERED "EMULADORES" FOLDER PANEL (exact match to "MUSIC / 1 ITEM" in 01:10 & 01:20!)
        let panel_w = (viewport.width() * 0.45).clamp(400.0, 560.0);
        let panel_rect = Rect::from_min_max(
            Pos2::new(viewport.left() + 52.0, viewport.top() + 48.0),
            Pos2::new(viewport.left() + 52.0 + panel_w, viewport.bottom() - 134.0),
        );
        let meta = format!("{} PERFILES", emus.len());
        draw_xbox_panel(&painter, panel_rect, Some("EMULADORES"), Some(&meta));

        // Family filter strip right inside top of panel
        let fam_rect = Rect::from_min_size(
            Pos2::new(panel_rect.left() + 18.0, panel_rect.top() + 46.0),
            Vec2::new(panel_rect.width() - 36.0, 28.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(fam_rect), |ui| {
            ui.horizontal(|ui| {
                for (i, fam) in EMU_FAMILIES.iter().enumerate() {
                    let act = i == self.emu_family_idx;
                    let btn = egui::Button::new(
                        RichText::new(fam.to_uppercase())
                            .font(FontId::monospace(10.5))
                            .color(if act { SELECT_TEXT } else { TEXT_SOFT }),
                    )
                    .fill(if act {
                        SELECT_BAR_FILL
                    } else {
                        Color32::from_rgba_unmultiplied(32, 10, 62, 185)
                    });
                    if ui.add(btn).clicked() {
                        self.emu_family_idx = i;
                        self.selected_emu_idx = 0;
                        self.audio.play_hover();
                    }
                }
            });
        });

        // Scrollable Xbox list of Emulators
        let list_rect = Rect::from_min_max(
            Pos2::new(panel_rect.left() + 18.0, panel_rect.top() + 82.0),
            Pos2::new(panel_rect.right() - 18.0, panel_rect.bottom() - 18.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
            ScrollArea::vertical()
                .id_salt("xbox_emus_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (idx, emu) in emus.iter().enumerate() {
                        let r_w = (ui.available_width() - 6.0).max(260.0);
                        let (r, _) = ui.allocate_exact_size(Vec2::new(r_w, 42.0), Sense::hover());
                        let sub = format!(
                            "{}  •  {}  •  {} carpetas",
                            emu.platform,
                            if emu.installed { "● DETECTADO" } else { "NO INSTALADO" },
                            emu.rom_dirs.len()
                        );
                        let resp = draw_xbox_menu_row(
                            ui,
                            r,
                            ("emu_row", &emu.id),
                            &emu.name,
                            Some(&sub),
                            idx == self.selected_emu_idx,
                            time,
                        );
                        if resp.hovered() && self.selected_emu_idx != idx {
                            self.selected_emu_idx = idx;
                            self.audio.play_hover();
                        }
                        if resp.clicked() {
                            self.selected_emu_idx = idx;
                            self.audio.play_select();
                        }
                        ui.add_space(5.0);
                    }
                });
        });

        // 3. XBOX AUDIO-CD STYLE TRANSPORT BAR DIRECTLY BELOW PANEL (Frames 01:20–01:30!)
        let bar_y = panel_rect.bottom() + 12.0;
        let btn_w = (panel_w - 24.0) / 4.0;
        let b0 = Rect::from_min_size(Pos2::new(panel_rect.left(), bar_y), Vec2::new(btn_w, 34.0));
        let b1 = Rect::from_min_size(
            Pos2::new(b0.right() + 8.0, bar_y),
            Vec2::new(btn_w, 34.0),
        );
        let b2 = Rect::from_min_size(
            Pos2::new(b1.right() + 8.0, bar_y),
            Vec2::new(btn_w, 34.0),
        );
        let b3 = Rect::from_min_size(
            Pos2::new(b2.right() + 8.0, bar_y),
            Vec2::new(btn_w, 34.0),
        );

        if draw_xbox_button(ui, b0, "emu_add_dir", "+ CARPETA ROMS", false).clicked() {
            if let Some(emu) = &selected_emu {
                self.open_picker(
                    "Seleccionar carpeta de ROMs",
                    DialogKind::Folder,
                    DialogTarget::AddRomDir(emu.id.clone()),
                );
            }
        }
        if draw_xbox_button(ui, b1, "emu_scan_sel", "⟳ ESCANEAR", true).clicked() {
            if let Some(emu) = &selected_emu {
                self.audio.play_select();
                self.trigger_sync_source("Emulador", Some(emu.id.clone()));
            }
        }
        if draw_xbox_button(ui, b2, "emu_edit_sel", "✎ EDITAR", false).clicked() {
            if let Some(emu) = selected_emu.clone() {
                let ext_text = emu.extensions.join(", ");
                self.modal = ActiveModal::EditEmulator {
                    profile: emu,
                    ext_text,
                    is_new: false,
                };
                self.audio.play_select();
            }
        }
        if draw_xbox_button(ui, b3, "emu_new_custom", "+ NUEVO", false).clicked() {
            let profile = EmulatorProfile {
                id: String::new(),
                name: String::new(),
                platform: String::new(),
                family: "Multi-Sistema".into(),
                executable: String::new(),
                alt_executables: vec![],
                args_template: "\"{rom}\"".into(),
                extensions: vec![".iso".into(), ".chd".into(), ".rom".into()],
                rom_dirs: vec![],
                accent: "#c084fc".into(),
                is_custom: true,
                installed: false,
                resolved_command: String::new(),
            };
            self.modal = ActiveModal::EditEmulator {
                profile,
                ext_text: ".iso, .chd, .rom, .zip".into(),
                is_new: true,
            };
            self.audio.play_select();
        }

        let (back, select, _, _) =
            draw_xbox_footer(ui, viewport, true, Some("ESCANEAR ROMS"), None, None);
        if back {
            self.navigate_to(Screen::Home, false);
        }
        if select {
            if let Some(emu) = &selected_emu {
                self.trigger_sync_source("Emulador", Some(emu.id.clone()));
            }
        }
    }

    // ═══════════════════════════════════════════════════════════════════════
    // SCREEN 4: FUENTES — Faithful Xbox "NETWORK SETTINGS" (Frames 02:05, 04:25)
    // ═══════════════════════════════════════════════════════════════════════

    fn execute_source_action(&mut self, idx: usize) {
        self.audio.play_select();
        match idx {
            0 => self.trigger_sync_all(),
            1 => self.trigger_sync_source("Steam", None),
            2 => self.trigger_sync_source("Lutris", None),
            3 => self.trigger_sync_source("Emulador", None),
            4 => self.trigger_sync_source("Heroic", None),
            _ => {
                self.modal = ActiveModal::ManualGame;
            }
        }
    }

    fn draw_sources_screen(&mut self, ui: &mut Ui, viewport: Rect, time: f64) {
        let painter = ui.painter().clone();

        // 1. LEFT-SIDE ANGLED BEVELED "FUENTES DE JUEGOS" PANEL (exact match to NETWORK SETTINGS 02:05!)
        let panel_w = (viewport.width() * 0.44).clamp(390.0, 520.0);
        let panel_h = 390.0;
        let panel_rect = Rect::from_min_size(
            Pos2::new(viewport.center().x - panel_w - 22.0, viewport.center().y - panel_h * 0.52),
            Vec2::new(panel_w, panel_h),
        );
        draw_xbox_panel(&painter, panel_rect, Some("FUENTES DE JUEGOS"), None);

        let items = [
            (
                "SINCRONIZAR TODO",
                "Escanea tus juegos de Steam, Lutris y todas tus carpetas de ROMs de emuladores (sin apps genéricas de PC).",
            ),
            (
                "STEAM",
                "Detecta librerías de Steam nativo y Flatpak leyendo libraryfolders.vdf, appmanifest_*.acf y portadas locales.",
            ),
            (
                "LUTRIS",
                "Importa tus juegos instalados desde la base de datos SQLite de Lutris (pga.db) y su caché de portadas.",
            ),
            (
                "EMULADORES (ROMS)",
                "Escanea todas las carpetas de ROMs configuradas en tus emuladores de PlayStation, Nintendo, Xbox y Sega.",
            ),
            (
                "HEROIC (EPIC / GOG)",
                "Importa opcionalmente juegos instalados de Epic Games (Legendary) y GOG desde Heroic Games Launcher.",
            ),
            (
                "+ AÑADIR JUEGO MANUAL",
                "Agrega cualquier juego manualmente: AppImage, binario, script .sh, Wine/Proton o ROM individual.",
            ),
        ];

        let mut run_idx: Option<usize> = None;
        for (i, (label, _)) in items.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(panel_rect.left() + 24.0, panel_rect.top() + 56.0 + i as f32 * 44.0),
                Vec2::new(panel_rect.width() - 48.0, 35.0),
            );
            let resp = draw_xbox_menu_row(
                ui,
                r,
                ("src_row", i),
                label,
                None,
                self.selected_source_idx == i,
                time,
            );
            if resp.hovered() && self.selected_source_idx != i {
                self.selected_source_idx = i;
                self.audio.play_hover();
            }
            if resp.clicked() {
                self.selected_source_idx = i;
                run_idx = Some(i);
            }
        }

        // Bottom beveled CONNECT-style button (exact 02:05 button below the options!)
        let connect_rect = Rect::from_min_size(
            Pos2::new(panel_rect.right() - 210.0, panel_rect.bottom() - 52.0),
            Vec2::new(184.0, 34.0),
        );
        let btn_lbl = if self.busy_label.is_some() {
            "SINCRONIZANDO..."
        } else if self.selected_source_idx == 5 {
            "ABRIR FORMULARIO"
        } else {
            "EJECUTAR SYNC"
        };
        if draw_xbox_button(ui, connect_rect, "src_connect_btn", btn_lbl, true).clicked()
            && self.busy_label.is_none()
        {
            run_idx = Some(self.selected_source_idx);
        }

        // 2. UPPER-RIGHT GLOWING ENERGY SPHERE (exact violet-crimson counterpart of 02:05 / 04:25!)
        let orb_r = 104.0;
        let orb_center = Pos2::new(panel_rect.right() + 170.0, panel_rect.top() + 115.0);
        draw_translucent_orb_shell(&painter, orb_center, orb_r, time, CRIMSON_RIZE);
        // Inner wireframe net over the sphere like 02:05
        painter.circle_stroke(orb_center, orb_r * 0.65, Stroke::new(1.2_f32, PURPLE_LIGHT));
        painter.circle_stroke(orb_center, orb_r * 0.36, Stroke::new(1.4_f32, Color32::WHITE));

        // 3. LOWER-RIGHT ANGLED DESCRIPTION & TELEMETRY BOX (exact 02:05 / 04:25 info box!)
        let desc_rect = Rect::from_min_size(
            Pos2::new(panel_rect.right() + 36.0, panel_rect.top() + 230.0),
            Vec2::new(330.0, 168.0),
        );
        draw_xbox_panel(&painter, desc_rect, None, None);

        let steam_n = self.games.iter().filter(|g| g.source == "steam").count();
        let lutris_n = self.games.iter().filter(|g| g.source == "lutris").count();
        let emu_n = self.games.iter().filter(|g| g.source == "emulator").count();
        let other_n = self
            .games
            .len()
            .saturating_sub(steam_n + lutris_n + emu_n);

        ui.scope_builder(egui::UiBuilder::new().max_rect(desc_rect.shrink(18.0)), |ui| {
            ui.label(
                RichText::new(items[self.selected_source_idx].1)
                    .font(FontId::proportional(13.0))
                    .color(TEXT_BRIGHT),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!(
                    "STEAM: {}  •  LUTRIS: {}  •  EMU: {}  •  OTROS: {}",
                    steam_n, lutris_n, emu_n, other_n
                ))
                .font(FontId::monospace(10.5))
                .color(PURPLE_LIGHT),
            );
            if let Some(busy) = &self.busy_label {
                ui.label(RichText::new(busy).font(FontId::monospace(11.0)).color(OK_GLOW));
            }
        });

        let (back, select, _, _) =
            draw_xbox_footer(ui, viewport, true, Some("SELECCIONAR"), None, None);
        if back {
            self.navigate_to(Screen::Home, false);
        }
        if select && self.busy_label.is_none() {
            run_idx = Some(self.selected_source_idx);
        }
        if let Some(idx) = run_idx {
            self.execute_source_action(idx);
        }
    }

    // ═══════════════════════════════════════════════════════════════════════
    // SCREEN 5: AJUSTES — Faithful Xbox "SETTINGS" + Dynamic Icon Orb (03:20–05:55)
    // ═══════════════════════════════════════════════════════════════════════

    fn draw_settings_screen(&mut self, ui: &mut Ui, ctx: &egui::Context, viewport: Rect, time: f64) {
        let painter = ui.painter().clone();

        // Pick dynamic 3D-style icon & trapezoid status badge for the Left Orb!
        let active_cat = match self.settings_sub {
            SettingsSub::Root => self.selected_setting_idx,
            SettingsSub::Audio => 0,
            SettingsSub::VideoCrt => 1,
            SettingsSub::Covers => 2,
            SettingsSub::Library => 3,
            SettingsSub::SystemInfo => 4,
        };
        let (orb_icon, badge_text): (SettingsOrbIcon, String) = match active_cat {
            0 => (
                SettingsOrbIcon::Audio,
                if self.settings.sound_enabled {
                    format!("VOL {}%", (self.settings.master_volume * 100.0) as u32)
                } else {
                    "SILENCIADO".into()
                },
            ),
            1 => (
                SettingsOrbIcon::VideoCrt,
                if self.settings.fullscreen {
                    "FULLSCREEN".into()
                } else if self.settings.borderless_window {
                    "SIN BORDES".into()
                } else if self.settings.crt_scanlines {
                    "CRT ACTIVO".into()
                } else {
                    "VENTANA".into()
                },
            ),
            2 => (
                SettingsOrbIcon::GlobeCovers,
                if self.settings.steamgriddb_api_key.trim().is_empty() {
                    "LIBRETRO / STEAM".into()
                } else {
                    "SGDB + LIBRETRO".into()
                },
            ),
            3 => (
                SettingsOrbIcon::Vault,
                format!("{} DISCOS", self.games.len()),
            ),
            _ => (
                SettingsOrbIcon::SystemInfo,
                "RUST NATIVO".into(),
            ),
        };

        let orb_r = (viewport.height() * 0.19).clamp(96.0, 146.0);
        let orb_center = Pos2::new(viewport.center().x - 245.0, viewport.center().y - 24.0);
        draw_settings_orb_icon(&painter, orb_center, orb_r, orb_icon, &badge_text, time);

        // Right-side beveled CONFIGURACIÓN panel (exact 03:50 / 04:05 / 04:10 / 05:40 placement!)
        let panel_w = (viewport.width() * 0.44).clamp(400.0, 520.0);
        let panel_h = 370.0;
        let panel_rect = Rect::from_min_size(
            Pos2::new(orb_center.x + orb_r + 48.0, viewport.center().y - panel_h * 0.52),
            Vec2::new(panel_w, panel_h),
        );

        let mut changed = false;

        match self.settings_sub {
            SettingsSub::Root => {
                draw_xbox_panel(&painter, panel_rect, Some("CONFIGURACIÓN"), None);
                let cats = [
                    "AUDIO",
                    "VIDEO Y CRT",
                    "PORTADAS ONLINE",
                    "BIBLIOTECA",
                    "INFO DEL SISTEMA",
                ];
                let mut open_idx: Option<usize> = None;
                for (i, label) in cats.iter().enumerate() {
                    let r = Rect::from_min_size(
                        Pos2::new(panel_rect.left() + 24.0, panel_rect.top() + 58.0 + i as f32 * 52.0),
                        Vec2::new(panel_rect.width() - 48.0, 40.0),
                    );
                    let resp = draw_xbox_menu_row(
                        ui,
                        r,
                        ("set_cat", i),
                        label,
                        None,
                        self.selected_setting_idx == i,
                        time,
                    );
                    if resp.hovered() && self.selected_setting_idx != i {
                        self.selected_setting_idx = i;
                        self.audio.play_hover();
                    }
                    if resp.clicked() {
                        self.selected_setting_idx = i;
                        open_idx = Some(i);
                    }
                }
                if let Some(i) = open_idx {
                    self.settings_sub = match i {
                        0 => SettingsSub::Audio,
                        1 => SettingsSub::VideoCrt,
                        2 => SettingsSub::Covers,
                        3 => SettingsSub::Library,
                        _ => SettingsSub::SystemInfo,
                    };
                    self.audio.play_select();
                }
            }

            SettingsSub::Audio => {
                draw_xbox_panel(&painter, panel_rect, Some("AUDIO"), Some("XBOX SYNTH"));
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(
                        Rect::from_min_max(
                            Pos2::new(panel_rect.left() + 26.0, panel_rect.top() + 56.0),
                            Pos2::new(panel_rect.right() - 26.0, panel_rect.bottom() - 22.0),
                        ),
                    ),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 12.0;
                        changed |= ui
                            .checkbox(
                                &mut self.settings.sound_enabled,
                                RichText::new("EFECTOS DE SONIDO DE INTERFAZ").font(FontId::monospace(12.5)),
                            )
                            .changed();
                        changed |= ui
                            .checkbox(
                                &mut self.settings.ambient_enabled,
                                RichText::new("AMBIENTE ESPACIAL XBOX 2001").font(FontId::monospace(12.5)),
                            )
                            .changed();
                        changed |= ui
                            .checkbox(
                                &mut self.settings.mute_when_unfocused,
                                RichText::new("SILENCIAR AL JUGAR / MINIMIZAR / PERDER FOCO")
                                    .font(FontId::monospace(12.0)),
                            )
                            .changed();
                        ui.label(RichText::new("VOLUMEN MAESTRO").font(FontId::monospace(11.5)).color(TEXT_SOFT));
                        changed |= ui
                            .add(egui::Slider::new(&mut self.settings.master_volume, 0.0..=1.0))
                            .changed();
                        ui.label(RichText::new("VOLUMEN AMBIENTE").font(FontId::monospace(11.5)).color(TEXT_SOFT));
                        changed |= ui
                            .add(egui::Slider::new(&mut self.settings.ambient_volume, 0.0..=1.0))
                            .changed();
                    },
                );
            }

            SettingsSub::VideoCrt => {
                draw_xbox_panel(&painter, panel_rect, Some("VIDEO Y CRT"), Some("F11 FULLSCREEN"));
                let mut window_mode_changed = false;
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(
                        Rect::from_min_max(
                            Pos2::new(panel_rect.left() + 26.0, panel_rect.top() + 56.0),
                            Pos2::new(panel_rect.right() - 26.0, panel_rect.bottom() - 22.0),
                        ),
                    ),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 12.0;
                        if ui
                            .checkbox(
                                &mut self.settings.fullscreen,
                                RichText::new("PANTALLA COMPLETA SIN BORDES  [F11 / ALT+ENTER]")
                                    .font(FontId::monospace(12.5)),
                            )
                            .changed()
                        {
                            changed = true;
                            window_mode_changed = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.settings.borderless_window,
                                RichText::new("VENTANA SIN BORDES (SIN BARRA DE TÍTULO)")
                                    .font(FontId::monospace(12.5)),
                            )
                            .changed()
                        {
                            changed = true;
                            window_mode_changed = true;
                        }
                        ui.separator();
                        changed |= ui
                            .checkbox(
                                &mut self.settings.crt_scanlines,
                                RichText::new("LÍNEAS DE ESCANEO CRT").font(FontId::monospace(12.5)),
                            )
                            .changed();
                        ui.label(
                            RichText::new("INTENSIDAD GLITCH CRT EN RIZE")
                                .font(FontId::monospace(11.5))
                                .color(TEXT_SOFT),
                        );
                        changed |= ui
                            .add(egui::Slider::new(&mut self.settings.rize_glitch_intensity, 0.0..=1.5))
                            .changed();
                        ui.label(
                            RichText::new("VELOCIDAD DEL FONDO ANIMADO (RIZE)")
                                .font(FontId::monospace(11.5))
                                .color(TEXT_SOFT),
                        );
                        changed |= ui
                            .add(egui::Slider::new(&mut self.settings.wireframe_speed, 0.0..=2.5))
                            .changed();
                    },
                );
                if window_mode_changed {
                    self.apply_window_mode(ctx);
                }
            }

            SettingsSub::Covers => {
                draw_xbox_panel(&painter, panel_rect, Some("PORTADAS ONLINE"), Some("SGDB + LIBRETRO"));
                let mut fetch_missing_now = false;
                let mut fetch_all_now = false;
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(
                        Rect::from_min_max(
                            Pos2::new(panel_rect.left() + 26.0, panel_rect.top() + 56.0),
                            Pos2::new(panel_rect.right() - 26.0, panel_rect.bottom() - 22.0),
                        ),
                    ),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 12.0;
                        changed |= ui
                            .checkbox(
                                &mut self.settings.auto_fetch_covers,
                                RichText::new("DESCARGAR PORTADAS AUTOMÁTICAMENTE AL SINCRONIZAR")
                                    .font(FontId::monospace(11.5)),
                            )
                            .changed();
                        ui.label(
                            RichText::new("STEAMGRIDDB API KEY:")
                                .font(FontId::monospace(12.0))
                                .color(PURPLE_LIGHT),
                        );
                        let key_resp = ui.add(
                            TextEdit::singleline(&mut self.settings.steamgriddb_api_key)
                                .password(true)
                                .desired_width(ui.available_width())
                                .hint_text("Pega tu API key de steamgriddb.com..."),
                        );
                        if key_resp.changed() {
                            changed = true;
                        }
                        if key_resp.lost_focus() && !self.settings.steamgriddb_api_key.trim().is_empty() {
                            fetch_missing_now = true;
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let (r1, _) = ui.allocate_exact_size(Vec2::new(210.0, 34.0), Sense::hover());
                            if draw_xbox_button(
                                ui,
                                r1,
                                "fetch_missing_covers_btn",
                                if self.cover_sync_active {
                                    "BUSCANDO..."
                                } else {
                                    "⟳ BUSCAR FALTANTES"
                                },
                                true,
                            )
                            .clicked()
                                && !self.cover_sync_active
                            {
                                fetch_missing_now = true;
                            }
                            ui.add_space(8.0);
                            let (r2, _) = ui.allocate_exact_size(Vec2::new(215.0, 34.0), Sense::hover());
                            if draw_xbox_button(
                                ui,
                                r2,
                                "fetch_all_covers_btn",
                                "↻ RECARGAR TODAS",
                                false,
                            )
                            .clicked()
                                && !self.cover_sync_active
                            {
                                fetch_all_now = true;
                            }
                        });

                        if let Some(busy) = &self.busy_label {
                            ui.label(
                                RichText::new(busy)
                                    .font(FontId::monospace(11.5))
                                    .color(OK_GLOW),
                            );
                        } else {
                            let missing_n = self
                                .games
                                .iter()
                                .filter(|g| {
                                    g.cover_path.trim().is_empty()
                                        || !std::path::Path::new(&g.cover_path).is_file()
                                })
                                .count();
                            ui.label(
                                RichText::new(format!(
                                    "DISCOS SIN PORTADA: {} / {}",
                                    missing_n,
                                    self.games.len()
                                ))
                                .font(FontId::monospace(11.5))
                                .color(TEXT_SOFT),
                            );
                        }
                    },
                );
                if changed {
                    let _ = self.db.save_settings(&self.settings);
                }
                if fetch_all_now {
                    self.audio.play_select();
                    self.trigger_auto_fetch_covers(false);
                } else if fetch_missing_now {
                    self.audio.play_select();
                    self.trigger_auto_fetch_covers(true);
                }
            }

            SettingsSub::Library => {
                draw_xbox_panel(&painter, panel_rect, Some("BIBLIOTECA"), Some("COMPORTAMIENTO"));
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(
                        Rect::from_min_max(
                            Pos2::new(panel_rect.left() + 26.0, panel_rect.top() + 56.0),
                            Pos2::new(panel_rect.right() - 26.0, panel_rect.bottom() - 22.0),
                        ),
                    ),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 14.0;
                        changed |= ui
                            .checkbox(
                                &mut self.settings.minimize_on_launch,
                                RichText::new("MINIMIZAR AL INICIAR UN JUEGO").font(FontId::monospace(13.0)),
                            )
                            .changed();
                        if ui
                            .checkbox(
                                &mut self.settings.show_hidden,
                                RichText::new("MOSTRAR DISCOS OCULTOS").font(FontId::monospace(13.0)),
                            )
                            .changed()
                        {
                            changed = true;
                            self.reload_data();
                        }
                        if ui.button("↺ RESTAURAR JUEGOS ELIMINADOS DE IMPORTADORES").clicked() {
                            if let Ok(n) = self.db.restore_removed_games() {
                                self.reload_data();
                                self.show_toast(format!("{} DISCOS RESTAURADOS", n), OK_GLOW);
                            }
                        }
                    },
                );
            }

            SettingsSub::SystemInfo => {
                // Exact homage to frame 05:40 SYSTEM INFO scrolling legal/tech panel!
                draw_xbox_panel(&painter, panel_rect, Some("INFO DEL SISTEMA"), Some("OPTIX v1.0"));
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(
                        Rect::from_min_max(
                            Pos2::new(panel_rect.left() + 26.0, panel_rect.top() + 56.0),
                            Pos2::new(panel_rect.right() - 26.0, panel_rect.bottom() - 22.0),
                        ),
                    ),
                    |ui| {
                        let pad = self
                            .gamepad
                            .connected_name
                            .as_deref()
                            .unwrap_or("NINGÚN MANDO CONECTADO");
                        ui.label(
                            RichText::new(format!(
                                "OPTIX UNIFIED GAME LAUNCHER\nEDICIÓN Y2K XBOX PURPLE // RIZE\n\nMOTOR: RUST NATIVO + OPENGL GPU\nAUDIO: SINTETIZADOR PROCEDURAL RODIO\nPORTADAS: STEAMGRIDDB + LIBRETRO + STEAM\nMANDO: {}\n\nBASE DE DATOS:\n{}\n\nDISCOS REGISTRADOS: {}\nEMULADORES: {}",
                                pad.to_uppercase(),
                                crate::config::db_path().display(),
                                self.games.len(),
                                self.emulators.len()
                            ))
                            .font(FontId::monospace(11.5))
                            .color(TEXT_BRIGHT),
                        );
                    },
                );
            }
        }

        if changed {
            self.audio.update_settings(
                self.settings.sound_enabled,
                self.settings.ambient_enabled,
                self.settings.master_volume,
                self.settings.ambient_volume,
            );
            let _ = self.db.save_settings(&self.settings);
        }

        let sel_lbl = if self.settings_sub == SettingsSub::Root {
            Some("SELECCIONAR")
        } else {
            None
        };
        let (back, select, _, _) = draw_xbox_footer(ui, viewport, true, sel_lbl, None, None);
        if back {
            if self.settings_sub != SettingsSub::Root {
                self.settings_sub = SettingsSub::Root;
                self.audio.play_back();
            } else {
                self.navigate_to(Screen::Home, false);
            }
        }
        if select && self.settings_sub == SettingsSub::Root {
            self.settings_sub = match self.selected_setting_idx {
                0 => SettingsSub::Audio,
                1 => SettingsSub::VideoCrt,
                2 => SettingsSub::Covers,
                3 => SettingsSub::Library,
                _ => SettingsSub::SystemInfo,
            };
            self.audio.play_select();
        }
    }

    // ═══════════════════════════════════════════════════════════════════════
    // AUTHENTIC XBOX DIALOG MODALS (Modeled on Frames 01:47, 03:05, 05:25)
    // ═══════════════════════════════════════════════════════════════════════

    fn draw_active_modal(&mut self, ctx: &egui::Context, viewport: Rect) {
        if matches!(self.modal, ActiveModal::None) {
            return;
        }

        // Dim background behind the Xbox modal dialog
        let layer = egui::LayerId::new(egui::Order::Middle, egui::Id::new("xbox_modal_dim"));
        ctx.layer_painter(layer).rect_filled(
            viewport,
            0.0_f32,
            Color32::from_rgba_unmultiplied(6, 1, 14, 178),
        );

        let modal_w = (viewport.width() * 0.62).clamp(520.0, 720.0);
        let modal_h = (viewport.height() * 0.72).clamp(420.0, 580.0);
        let modal_rect = Rect::from_center_size(viewport.center(), Vec2::new(modal_w, modal_h));

        let title = match &self.modal {
            ActiveModal::ManualGame => "AÑADIR JUEGO MANUAL",
            ActiveModal::EditGame(_) => "EDITAR PROPIEDADES DEL DISCO",
            ActiveModal::CoverSearch(_) => "BUSCAR PORTADA ONLINE",
            ActiveModal::EditEmulator { is_new, .. } => {
                if *is_new {
                    "NUEVO EMULADOR PERSONALIZADO"
                } else {
                    "EDITAR PERFIL DE EMULADOR"
                }
            }
            ActiveModal::None => "",
        };

        egui::Area::new(egui::Id::new("xbox_modal_area"))
            .order(egui::Order::Foreground)
            .fixed_pos(modal_rect.min)
            .show(ctx, |ui| {
                ui.set_min_size(modal_rect.size());
                ui.set_max_size(modal_rect.size());
                draw_xbox_panel(ui.painter(), modal_rect, Some(title), Some("ESC VOLVER"));

                let content_rect = Rect::from_min_max(
                    Pos2::new(modal_rect.left() + 24.0, modal_rect.top() + 50.0),
                    Pos2::new(modal_rect.right() - 24.0, modal_rect.bottom() - 20.0),
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                    let modal_state = std::mem::replace(&mut self.modal, ActiveModal::None);
                    match modal_state {
                        ActiveModal::ManualGame => {
                            let keep = self.render_manual_game_modal(ui);
                            if keep {
                                self.modal = ActiveModal::ManualGame;
                            }
                        }
                        ActiveModal::EditGame(mut game) => {
                            let keep = self.render_edit_game_modal(ui, &mut game);
                            if keep {
                                self.modal = ActiveModal::EditGame(game);
                            }
                        }
                        ActiveModal::CoverSearch(game) => {
                            let keep = self.render_cover_search_modal(ui, &game);
                            if keep {
                                self.modal = ActiveModal::CoverSearch(game);
                            }
                        }
                        ActiveModal::EditEmulator {
                            mut profile,
                            mut ext_text,
                            is_new,
                        } => {
                            let keep =
                                self.render_edit_emulator_modal(ui, &mut profile, &mut ext_text, is_new);
                            if keep {
                                self.modal = ActiveModal::EditEmulator {
                                    profile,
                                    ext_text,
                                    is_new,
                                };
                            }
                        }
                        ActiveModal::None => {}
                    }
                });
            });
    }

    fn render_manual_game_modal(&mut self, ui: &mut Ui) -> bool {
        let mut keep = true;
        ScrollArea::vertical().max_height(ui.available_height() - 46.0).show(ui, |ui| {
            egui::Grid::new("xbox_manual_grid")
                .num_columns(2)
                .spacing([12.0, 9.0])
                .show(ui, |ui| {
                    ui.label("Nombre *:");
                    ui.add(TextEdit::singleline(&mut self.manual_form.name).desired_width(380.0));
                    ui.end_row();

                    ui.label("Plataforma:");
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut self.manual_form.platform).desired_width(170.0));
                        ui.label("Familia:");
                        ui.add(TextEdit::singleline(&mut self.manual_form.family).desired_width(140.0));
                    });
                    ui.end_row();

                    ui.label("Ejecutable / AppImage:");
                    ui.horizontal(|ui| {
                        ui.add(
                            TextEdit::singleline(&mut self.manual_form.executable)
                                .desired_width(310.0)
                                .hint_text("/ruta/juego.AppImage o wine game.exe"),
                        );
                        if ui.button("📂").clicked() {
                            self.open_picker(
                                "Seleccionar ejecutable o AppImage",
                                DialogKind::AnyFile,
                                DialogTarget::ManualExecutable,
                            );
                        }
                    });
                    ui.end_row();

                    ui.label("Argumentos:");
                    ui.add(TextEdit::singleline(&mut self.manual_form.args).desired_width(380.0));
                    ui.end_row();

                    ui.label("Carpeta de trabajo:");
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut self.manual_form.workdir).desired_width(310.0));
                        if ui.button("📁").clicked() {
                            self.open_picker(
                                "Seleccionar carpeta de trabajo",
                                DialogKind::Folder,
                                DialogTarget::ManualWorkdir,
                            );
                        }
                    });
                    ui.end_row();

                    ui.label("O ROM + Emulador:");
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut self.manual_form.rom_path).desired_width(190.0));
                        if ui.button("📂").clicked() {
                            self.open_picker(
                                "Seleccionar archivo ROM",
                                DialogKind::AnyFile,
                                DialogTarget::ManualRom,
                            );
                        }
                        egui::ComboBox::from_id_salt("modal_emu_pick")
                            .selected_text(if self.manual_form.emulator_id.is_empty() {
                                "Sin emulador".to_string()
                            } else {
                                self.emulators
                                    .iter()
                                    .find(|e| e.id == self.manual_form.emulator_id)
                                    .map(|e| e.name.clone())
                                    .unwrap_or_else(|| self.manual_form.emulator_id.clone())
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.manual_form.emulator_id,
                                    String::new(),
                                    "Sin emulador",
                                );
                                for e in &self.emulators {
                                    ui.selectable_value(
                                        &mut self.manual_form.emulator_id,
                                        e.id.clone(),
                                        format!("{} ({})", e.name, e.platform),
                                    );
                                }
                            });
                    });
                    ui.end_row();

                    ui.label("O URI:");
                    ui.add(TextEdit::singleline(&mut self.manual_form.launch_uri).desired_width(380.0));
                    ui.end_row();

                    ui.label("Portada local:");
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut self.manual_form.cover_path).desired_width(310.0));
                        if ui.button("🖼").clicked() {
                            self.open_picker(
                                "Seleccionar imagen de portada",
                                DialogKind::ImageFile,
                                DialogTarget::ManualCover,
                            );
                        }
                    });
                    ui.end_row();
                });
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (r1, _) = ui.allocate_exact_size(Vec2::new(190.0, 34.0), Sense::hover());
            if draw_xbox_button(ui, r1, "manual_save_btn", "GUARDAR DISCO", true).clicked() {
                let name = self.manual_form.name.trim().to_string();
                if name.is_empty() {
                    self.show_toast("INDICA EL NOMBRE DEL JUEGO", WARN_GLOW);
                } else {
                    let is_emu = !self.manual_form.rom_path.trim().is_empty()
                        && !self.manual_form.emulator_id.is_empty();
                    let (platform, family) = if is_emu {
                        self.emulators
                            .iter()
                            .find(|e| e.id == self.manual_form.emulator_id)
                            .map(|e| (e.platform.clone(), e.family.clone()))
                            .unwrap_or_else(|| {
                                (
                                    self.manual_form.platform.clone(),
                                    self.manual_form.family.clone(),
                                )
                            })
                    } else {
                        (
                            self.manual_form.platform.clone(),
                            self.manual_form.family.clone(),
                        )
                    };
                    let game = Game {
                        source: if is_emu { "emulator".into() } else { "manual".into() },
                        name: name.clone(),
                        platform,
                        family,
                        executable: self.manual_form.executable.trim().to_string(),
                        args: self.manual_form.args.trim().to_string(),
                        workdir: self.manual_form.workdir.trim().to_string(),
                        launch_uri: self.manual_form.launch_uri.trim().to_string(),
                        rom_path: self.manual_form.rom_path.trim().to_string(),
                        emulator_id: self.manual_form.emulator_id.clone(),
                        notes: self.manual_form.notes.trim().to_string(),
                        ..Game::default()
                    };
                    if let Ok(id) = self.db.save_game(&game) {
                        if !self.manual_form.cover_path.trim().is_empty() {
                            let p = PathBuf::from(self.manual_form.cover_path.trim());
                            if let Ok(cached) = import_local_cover(&id, &p) {
                                let _ = self.db.set_cover(&id, &cached);
                            }
                        }
                        self.manual_form = ManualGameForm::default();
                        self.reload_data();
                        self.audio.play_select();
                        self.show_toast(format!("DISCO '{}' GUARDADO", name.to_uppercase()), OK_GLOW);
                        if self.settings.auto_fetch_covers {
                            self.trigger_auto_fetch_covers(true);
                        }
                        keep = false;
                    }
                }
            }
            ui.add_space(10.0);
            let (r2, _) = ui.allocate_exact_size(Vec2::new(140.0, 34.0), Sense::hover());
            if draw_xbox_button(ui, r2, "manual_cancel_btn", "CANCELAR", false).clicked() {
                self.audio.play_back();
                keep = false;
            }
        });
        keep
    }

    fn render_edit_game_modal(&mut self, ui: &mut Ui, game: &mut Game) -> bool {
        let mut keep = true;
        ScrollArea::vertical().max_height(ui.available_height() - 46.0).show(ui, |ui| {
            egui::Grid::new("xbox_edit_game_grid")
                .num_columns(2)
                .spacing([12.0, 9.0])
                .show(ui, |ui| {
                    ui.label("Nombre:");
                    ui.add(TextEdit::singleline(&mut game.name).desired_width(380.0));
                    ui.end_row();
                    ui.label("Plataforma:");
                    ui.add(TextEdit::singleline(&mut game.platform).desired_width(220.0));
                    ui.end_row();
                    ui.label("Ejecutable:");
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut game.executable).desired_width(320.0));
                        if ui.button("📂").clicked() {
                            self.open_picker(
                                "Seleccionar ejecutable",
                                DialogKind::AnyFile,
                                DialogTarget::EditGameExecutable,
                            );
                        }
                    });
                    ui.end_row();
                    ui.label("Argumentos:");
                    ui.add(TextEdit::singleline(&mut game.args).desired_width(380.0));
                    ui.end_row();
                    ui.label("ROM / URI:");
                    if !game.rom_path.is_empty() || game.source == "emulator" {
                        ui.add(TextEdit::singleline(&mut game.rom_path).desired_width(380.0));
                    } else {
                        ui.add(TextEdit::singleline(&mut game.launch_uri).desired_width(380.0));
                    }
                    ui.end_row();
                    ui.label("Notas:");
                    ui.add(TextEdit::singleline(&mut game.notes).desired_width(380.0));
                    ui.end_row();
                    ui.label("Opciones:");
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut game.favorite, "Favorito");
                        ui.checkbox(&mut game.hidden, "Ocultar");
                    });
                    ui.end_row();
                });
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (r1, _) = ui.allocate_exact_size(Vec2::new(170.0, 34.0), Sense::hover());
            if draw_xbox_button(ui, r1, "edit_game_save", "GUARDAR", true).clicked() {
                let _ = self.db.save_game(game);
                self.disc_cache.invalidate(&game.id);
                self.reload_data();
                self.audio.play_select();
                self.show_toast("PROPIEDADES GUARDADAS", OK_GLOW);
                keep = false;
            }
            ui.add_space(10.0);
            let (r2, _) = ui.allocate_exact_size(Vec2::new(140.0, 34.0), Sense::hover());
            if draw_xbox_button(ui, r2, "edit_game_cancel", "CANCELAR", false).clicked() {
                self.audio.play_back();
                keep = false;
            }
        });
        keep
    }

    fn render_cover_search_modal(&mut self, ui: &mut Ui, game: &Game) -> bool {
        let mut keep = true;
        let mut run_search = false;
        let mut download_url: Option<String> = None;

        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.cover_query)
                    .desired_width(ui.available_width() - 165.0)
                    .hint_text("Nombre del juego..."),
            );
            let (rb, _) = ui.allocate_exact_size(Vec2::new(150.0, 30.0), Sense::hover());
            if draw_xbox_button(
                ui,
                rb,
                "cover_search_go",
                if self.cover_searching { "BUSCANDO..." } else { "BUSCAR" },
                true,
            )
            .clicked()
                && !self.cover_searching
            {
                run_search = true;
            }
        });

        ui.add_space(10.0);
        ScrollArea::vertical().max_height(ui.available_height() - 50.0).show(ui, |ui| {
            if self.cover_results.is_empty() && !self.cover_searching {
                ui.label(
                    RichText::new("Pulsa BUSCAR para descargar portadas desde SteamGridDB, Libretro Thumbnails o Steam Store.")
                        .color(TEXT_MUTED),
                );
            }
            for (i, cand) in self.cover_results.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("[{}]", cand.provider))
                            .font(FontId::monospace(11.0))
                            .color(PURPLE_LIGHT),
                    );
                    ui.label(&cand.title);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (rb, _) = ui.allocate_exact_size(Vec2::new(124.0, 26.0), Sense::hover());
                        if draw_xbox_button(ui, rb, ("apply_cov", i), "APLICAR", false).clicked() {
                            download_url = Some(cand.url.clone());
                        }
                    });
                });
                ui.add_space(4.0);
            }
        });

        ui.add_space(6.0);
        let (rc, _) = ui.allocate_exact_size(Vec2::new(140.0, 32.0), Sense::hover());
        if draw_xbox_button(ui, rc, "cover_search_close", "CERRAR", false).clicked() {
            self.audio.play_back();
            keep = false;
        }

        if run_search {
            self.cover_searching = true;
            self.cover_results.clear();
            let q = self.cover_query.clone();
            let key = self.settings.steamgriddb_api_key.clone();
            let gid = game.id.clone();
            let plat = game.platform.clone();
            let rom = game.rom_path.clone();
            let tx = self.tx.clone();
            thread::spawn(move || {
                let results = search_covers_online(&q, &key, &plat, &rom);
                let _ = tx.send(BgMessage::CoverSearchResults {
                    game_id: gid,
                    results,
                });
            });
        }

        if let Some(url) = download_url {
            let gid = game.id.clone();
            let tx = self.tx.clone();
            self.show_toast("DESCARGANDO PORTADA...", PURPLE_LIGHT);
            thread::spawn(move || match download_cover(&gid, &url) {
                Ok(path) => {
                    let _ = tx.send(BgMessage::CoverApplied {
                        game_id: gid,
                        path,
                        ok: true,
                        message: "PORTADA APLICADA AL DISCO".into(),
                    });
                }
                Err(e) => {
                    let _ = tx.send(BgMessage::CoverApplied {
                        game_id: gid,
                        path: String::new(),
                        ok: false,
                        message: e,
                    });
                }
            });
            keep = false;
        }

        keep
    }

    fn render_edit_emulator_modal(
        &mut self,
        ui: &mut Ui,
        profile: &mut EmulatorProfile,
        ext_text: &mut String,
        is_new: bool,
    ) -> bool {
        let mut keep = true;
        ScrollArea::vertical().max_height(ui.available_height() - 48.0).show(ui, |ui| {
            egui::Grid::new("xbox_edit_emu_grid")
                .num_columns(2)
                .spacing([12.0, 9.0])
                .show(ui, |ui| {
                    ui.label("Nombre *:");
                    ui.add(TextEdit::singleline(&mut profile.name).desired_width(360.0));
                    ui.end_row();
                    ui.label("Plataforma:");
                    ui.add(TextEdit::singleline(&mut profile.platform).desired_width(240.0));
                    ui.end_row();
                    ui.label("Familia:");
                    ui.add(TextEdit::singleline(&mut profile.family).desired_width(240.0));
                    ui.end_row();
                    ui.label("Ejecutable *:");
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut profile.executable).desired_width(300.0));
                        if ui.button("📂").clicked() {
                            self.open_picker(
                                "Seleccionar ejecutable o AppImage del emulador",
                                DialogKind::AnyFile,
                                DialogTarget::EditEmulatorExecutable,
                            );
                        }
                    });
                    ui.end_row();
                    ui.label("Argumentos ({rom}):");
                    ui.add(TextEdit::singleline(&mut profile.args_template).desired_width(360.0));
                    ui.end_row();
                    ui.label("Extensiones:");
                    ui.add(TextEdit::singleline(ext_text).desired_width(360.0));
                    ui.end_row();
                });

            if !profile.rom_dirs.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new("CARPETAS DE ROMS:").font(FontId::monospace(11.5)).color(PURPLE_LIGHT));
                let mut rm_idx: Option<usize> = None;
                for (i, d) in profile.rom_dirs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(d);
                        if ui.small_button("✕").clicked() {
                            rm_idx = Some(i);
                        }
                    });
                }
                if let Some(i) = rm_idx {
                    profile.rom_dirs.remove(i);
                }
            }
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (r1, _) = ui.allocate_exact_size(Vec2::new(165.0, 34.0), Sense::hover());
            if draw_xbox_button(ui, r1, "emu_modal_save", "GUARDAR", true).clicked() {
                if profile.name.trim().is_empty() || profile.executable.trim().is_empty() {
                    self.show_toast("INDICA NOMBRE Y EJECUTABLE", WARN_GLOW);
                } else {
                    profile.extensions = ext_text
                        .split([',', ';'])
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .map(|s| {
                            if s.starts_with('.') {
                                s.to_string()
                            } else {
                                format!(".{}", s)
                            }
                        })
                        .collect();
                    let _ = self.db.save_emulator(profile);
                    self.reload_data();
                    self.audio.play_select();
                    self.show_toast(
                        if is_new {
                            "EMULADOR CREADO"
                        } else {
                            "EMULADOR ACTUALIZADO"
                        },
                        OK_GLOW,
                    );
                    keep = false;
                }
            }
            ui.add_space(10.0);
            let (r2, _) = ui.allocate_exact_size(Vec2::new(130.0, 34.0), Sense::hover());
            if draw_xbox_button(ui, r2, "emu_modal_cancel", "CANCELAR", false).clicked() {
                self.audio.play_back();
                keep = false;
            }
            if !is_new && profile.is_custom {
                ui.add_space(10.0);
                let (r3, _) = ui.allocate_exact_size(Vec2::new(130.0, 34.0), Sense::hover());
                if draw_xbox_button(ui, r3, "emu_modal_delete", "ELIMINAR", false).clicked() {
                    let _ = self.db.delete_emulator(&profile.id);
                    self.reload_data();
                    self.audio.play_back();
                    self.show_toast("EMULADOR ELIMINADO", WARN_GLOW);
                    keep = false;
                }
            }
        });
        keep
    }
}

impl eframe::App for GdisksApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_bg_messages();

        // Automatically mute Gdisks audio whenever a game is running, window is minimized, or unfocused!
        let (is_minimized, is_unfocused) = ctx.input(|i| {
            let vp = i.viewport();
            (
                vp.minimized.unwrap_or(false),
                vp.focused == Some(false),
            )
        });
        let should_mute = self.capture_dir.is_some()
            || self.running.has_any_running()
            || is_minimized
            || (self.settings.mute_when_unfocused && is_unfocused);
        self.audio.set_suspended(should_mute);
        self.tick_screenshot_capture(ctx);

        self.handle_navigation_inputs(ctx);

        let time = ctx.input(|i| i.time);
        ctx.request_repaint_after(Duration::from_millis(16));

        let viewport = ctx.screen_rect();

        // Smooth 3D Xbox chamber camera orbit per screen + mouse depth parallax!
        let (target_yaw, target_pitch, target_zoom) = match self.screen {
            Screen::Home => (0.0_f32, 0.0_f32, 1.00_f32),
            Screen::Library => (0.62, -0.14, 0.92),
            Screen::GameDetail => (1.05, -0.05, 0.86),
            Screen::Emulators => (-0.58, 0.16, 0.94),
            Screen::Sources => (1.38, 0.18, 0.95),
            Screen::Settings => (-1.15, -0.16, 0.90),
        };
        let dt_lerp = 0.075_f32;
        self.cam_yaw += (target_yaw - self.cam_yaw) * dt_lerp;
        self.cam_pitch += (target_pitch - self.cam_pitch) * dt_lerp;
        self.cam_zoom += (target_zoom - self.cam_zoom) * dt_lerp;

        let target_par = ctx
            .input(|i| i.pointer.hover_pos())
            .map(|p| {
                Vec2::new(
                    ((p.x - viewport.center().x) / (viewport.width() * 0.5).max(1.0)).clamp(-1.0, 1.0),
                    ((p.y - viewport.center().y) / (viewport.height() * 0.5).max(1.0)).clamp(-1.0, 1.0),
                )
            })
            .unwrap_or(Vec2::ZERO);
        self.cam_parallax += (target_par - self.cam_parallax) * 0.08;

        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        draw_xbox_wireframe_bg(
            &bg_painter,
            viewport,
            self.bg_y2k_texture.as_ref().map(|t| t.id()),
            time,
            self.settings.wireframe_speed,
            self.settings.crt_scanlines,
            BgCamera {
                yaw: self.cam_yaw,
                pitch: self.cam_pitch,
                zoom: self.cam_zoom,
                parallax: self.cam_parallax,
                audio_active: !should_mute && self.settings.ambient_enabled,
            },
        );

        // Full-screen authentic 2001 Xbox UI — NO top navbar!
        egui::CentralPanel::default()
            .frame(Frame::NONE.inner_margin(Margin::ZERO))
            .show(ctx, |ui| match self.screen {
                Screen::Home => self.draw_home_screen(ui, viewport, time),
                Screen::Library => self.draw_library_screen(ui, ctx, viewport, time),
                Screen::GameDetail => self.draw_game_detail_screen(ui, ctx, viewport, time),
                Screen::Emulators => self.draw_emulators_screen(ui, viewport, time),
                Screen::Sources => self.draw_sources_screen(ui, viewport, time),
                Screen::Settings => self.draw_settings_screen(ui, ctx, viewport, time),
            });

        // Authentic Xbox Modal Dialog if open
        self.draw_active_modal(ctx, viewport);

        // Clean subtle 120ms dark CRT fade on screen switch (no expanding purple circle animation!)
        if let Some(started) = self.transition_start {
            let progress = started.elapsed().as_secs_f32() / 0.12;
            if progress < 1.0 {
                let fg = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("xbox_orb_transition"),
                ));
                draw_orb_transition_overlay(&fg, viewport, progress);
            } else {
                self.transition_start = None;
            }
        }

        // Subtle Xbox HUD toast at top-center
        if let Some((msg, col, until)) = self.toast.clone() {
            if Instant::now() < until {
                let fg = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("gdisks_toast"),
                ));
                let box_w = (msg.len() as f32 * 8.0 + 48.0).clamp(240.0, 580.0);
                let rect = Rect::from_center_size(
                    Pos2::new(viewport.center().x, viewport.top() + 26.0),
                    Vec2::new(box_w, 30.0),
                );
                fg.add(Shape::convex_polygon(
                    chamfer_poly(rect, 10.0, 10.0, 10.0, 10.0),
                    GLASS_DARK,
                    Stroke::new(1.4_f32, col),
                ));
                fg.text(rect.center(), Align2::CENTER_CENTER, msg, FontId::monospace(11.5), col);
            } else {
                self.toast = None;
            }
        }
    }
}
