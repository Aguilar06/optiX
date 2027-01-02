use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::fs;
use std::sync::Arc;

// ── OptiX v2.0 Palette: Y2K Optical Hardware × Smoked Obsidian × Electric Violet × Rize Crimson ──
pub const BG_VOID: Color32 = Color32::from_rgb(5, 2, 10);

// Smoked obsidian glass surfaces (premultiplied RGBA for const)
pub const GLASS_DARK: Color32 = Color32::from_rgba_premultiplied(8, 3, 18, 224);
pub const GLASS_PANEL: Color32 = Color32::from_rgba_premultiplied(15, 6, 30, 212);
pub const GLASS_ROW_IDLE: Color32 = Color32::from_rgba_premultiplied(22, 9, 44, 178);

// Razor-sharp Y2K hairline borders (no chunky thick purple outlines)
pub const GLASS_BORDER: Color32 = Color32::from_rgba_premultiplied(148, 96, 222, 185);
pub const GLASS_BORDER_DIM: Color32 = Color32::from_rgba_premultiplied(78, 44, 132, 128);
pub const WIRE_TENDRIL: Color32 = Color32::from_rgba_premultiplied(136, 86, 210, 145);

// High-contrast blazing white-lavender selection blade
pub const SELECT_BAR_FILL: Color32 = Color32::from_rgb(236, 212, 255);
pub const SELECT_BAR_GLOSS: Color32 = Color32::from_rgba_premultiplied(205, 198, 210, 210);
pub const SELECT_BAR_RIM: Color32 = Color32::from_rgb(255, 250, 255);
pub const SELECT_TEXT: Color32 = Color32::from_rgb(14, 4, 26);

// Core optical spectrum accents
pub const PURPLE_CORE: Color32 = Color32::from_rgb(168, 85, 247);
pub const PURPLE_ELECTRIC: Color32 = Color32::from_rgb(206, 138, 255);
pub const PURPLE_LIGHT: Color32 = Color32::from_rgb(242, 226, 255);
pub const MAGENTA_GLOW: Color32 = Color32::from_rgb(228, 72, 252);
pub const CRIMSON_RIZE: Color32 = Color32::from_rgb(255, 42, 104);
pub const OPTICAL_CYAN: Color32 = Color32::from_rgb(138, 232, 255);

pub const TEXT_BRIGHT: Color32 = Color32::from_rgb(244, 236, 255);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(186, 160, 220);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(126, 102, 162);

pub const OK_GLOW: Color32 = Color32::from_rgb(128, 252, 202);
pub const WARN_GLOW: Color32 = Color32::from_rgb(255, 206, 112);

pub fn apply_xbox_purple_theme(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let prop_candidates = [
        "/usr/share/fonts/TTF/DejaVuSansCondensed-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
    ];
    for p in prop_candidates {
        if let Ok(bytes) = fs::read(p) {
            fonts
                .font_data
                .insert("optix_sans".into(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "optix_sans".into());
            break;
        }
    }
    let mono_candidates = [
        "/usr/share/fonts/Adwaita/AdwaitaMono-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono-Bold.ttf",
    ];
    for p in mono_candidates {
        if let Ok(bytes) = fs::read(p) {
            fonts
                .font_data
                .insert("optix_mono".into(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "optix_mono".into());
            break;
        }
    }
    ctx.set_fonts(fonts);

    let mut vis = Visuals::dark();
    vis.window_fill = Color32::from_rgba_unmultiplied(10, 4, 22, 244);
    vis.panel_fill = Color32::TRANSPARENT;
    vis.extreme_bg_color = Color32::from_rgb(8, 3, 18);
    vis.faint_bg_color = Color32::from_rgba_unmultiplied(36, 14, 68, 125);
    vis.window_stroke = Stroke::new(1.0_f32, GLASS_BORDER);
    vis.window_corner_radius = CornerRadius::same(4);

    vis.widgets.noninteractive.bg_fill = GLASS_DARK;
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, GLASS_BORDER_DIM);

    vis.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(24, 9, 48, 210);
    vis.widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(20, 7, 40, 195);
    vis.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    vis.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, GLASS_BORDER_DIM);
    vis.widgets.inactive.corner_radius = CornerRadius::same(2);

    vis.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(92, 42, 168, 232);
    vis.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(74, 32, 140, 220);
    vis.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, Color32::WHITE);
    vis.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, SELECT_BAR_RIM);
    vis.widgets.hovered.corner_radius = CornerRadius::same(2);

    vis.widgets.active.bg_fill = SELECT_BAR_FILL;
    vis.widgets.active.weak_bg_fill = PURPLE_ELECTRIC;
    vis.widgets.active.fg_stroke = Stroke::new(1.4_f32, SELECT_TEXT);
    vis.widgets.active.bg_stroke = Stroke::new(1.4_f32, Color32::WHITE);
    vis.widgets.active.corner_radius = CornerRadius::same(2);

    vis.selection.bg_fill = Color32::from_rgba_unmultiplied(186, 118, 255, 195);
    vis.selection.stroke = Stroke::new(1.2_f32, SELECT_BAR_RIM);

    ctx.set_visuals(vis);
}

pub fn source_badge_color(source: &str) -> Color32 {
    match source {
        "steam" => OPTICAL_CYAN,
        "lutris" => Color32::from_rgb(255, 184, 112),
        "emulator" => Color32::from_rgb(220, 148, 255),
        "heroic" => OK_GLOW,
        _ => Color32::from_rgb(255, 126, 186),
    }
}

pub fn format_playtime(secs: u64) -> String {
    if secs < 60 {
        return "0 min".into();
    }
    let mins = secs / 60;
    if mins < 60 {
        format!("{} min", mins)
    } else {
        format!("{:.1} h", mins as f64 / 60.0)
    }
}

pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let head: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{}…", head)
    }
}
