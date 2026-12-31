use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::fs;
use std::sync::Arc;

// ── Authentic 2001 Original Xbox Palette — Shifted from Emerald/Chartreuse to Royal/Electric Purple ──
// Deep atmospheric background mist (equivalent to the dark green Xbox background)
pub const BG_VOID: Color32 = Color32::from_rgb(7, 2, 14);

// Translucent Xbox glass frames & beveled borders (premultiplied RGBA for const)
pub const GLASS_DARK: Color32 = Color32::from_rgba_premultiplied(10, 3, 22, 212);
pub const GLASS_PANEL: Color32 = Color32::from_rgba_premultiplied(20, 7, 40, 198);
pub const GLASS_ROW_IDLE: Color32 = Color32::from_rgba_premultiplied(28, 10, 56, 165);
pub const GLASS_BORDER: Color32 = Color32::from_rgba_premultiplied(127, 70, 195, 195);
pub const GLASS_BORDER_DIM: Color32 = Color32::from_rgba_premultiplied(65, 29, 109, 130);
pub const WIRE_TENDRIL: Color32 = Color32::from_rgba_premultiplied(108, 66, 155, 155);

// Blazing selected highlight bar (purple counterpart of the iconic bright chartreuse-yellow Xbox bar!)
pub const SELECT_BAR_FILL: Color32 = Color32::from_rgb(214, 148, 255);
pub const SELECT_BAR_GLOSS: Color32 = Color32::from_rgba_premultiplied(151, 141, 155, 155);
pub const SELECT_BAR_RIM: Color32 = Color32::from_rgb(252, 242, 255);
pub const SELECT_TEXT: Color32 = Color32::from_rgb(18, 4, 34);

// Core accents
pub const PURPLE_CORE: Color32 = Color32::from_rgb(168, 85, 247);
pub const PURPLE_ELECTRIC: Color32 = Color32::from_rgb(206, 130, 255);
pub const PURPLE_LIGHT: Color32 = Color32::from_rgb(236, 214, 255);
pub const MAGENTA_GLOW: Color32 = Color32::from_rgb(224, 64, 251);
pub const CRIMSON_RIZE: Color32 = Color32::from_rgb(255, 42, 104);

pub const TEXT_BRIGHT: Color32 = Color32::from_rgb(238, 224, 255);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(192, 162, 230);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(144, 112, 186);

pub const OK_GLOW: Color32 = Color32::from_rgb(148, 255, 206);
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
                .insert("xbox_sans".into(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "xbox_sans".into());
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
                .insert("xbox_mono".into(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "xbox_mono".into());
            break;
        }
    }
    ctx.set_fonts(fonts);

    let mut vis = Visuals::dark();
    vis.window_fill = Color32::from_rgba_unmultiplied(12, 4, 24, 242);
    vis.panel_fill = Color32::TRANSPARENT;
    vis.extreme_bg_color = Color32::from_rgb(10, 3, 22);
    vis.faint_bg_color = Color32::from_rgba_unmultiplied(46, 16, 88, 120);
    vis.window_stroke = Stroke::new(1.5_f32, GLASS_BORDER);
    vis.window_corner_radius = CornerRadius::same(8);

    vis.widgets.noninteractive.bg_fill = GLASS_DARK;
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, GLASS_BORDER_DIM);

    vis.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(36, 12, 70, 200);
    vis.widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(28, 10, 56, 185);
    vis.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    vis.widgets.inactive.bg_stroke = Stroke::new(1.2_f32, GLASS_BORDER);
    vis.widgets.inactive.corner_radius = CornerRadius::same(4);

    vis.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(132, 58, 226, 228);
    vis.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(104, 42, 188, 215);
    vis.widgets.hovered.fg_stroke = Stroke::new(1.4_f32, Color32::WHITE);
    vis.widgets.hovered.bg_stroke = Stroke::new(1.6_f32, SELECT_BAR_RIM);
    vis.widgets.hovered.corner_radius = CornerRadius::same(4);

    vis.widgets.active.bg_fill = SELECT_BAR_FILL;
    vis.widgets.active.weak_bg_fill = PURPLE_ELECTRIC;
    vis.widgets.active.fg_stroke = Stroke::new(1.5_f32, SELECT_TEXT);
    vis.widgets.active.bg_stroke = Stroke::new(2.0_f32, Color32::WHITE);
    vis.widgets.active.corner_radius = CornerRadius::same(4);

    vis.selection.bg_fill = Color32::from_rgba_unmultiplied(186, 108, 255, 195);
    vis.selection.stroke = Stroke::new(1.4_f32, SELECT_BAR_RIM);

    ctx.set_visuals(vis);
}

pub fn source_badge_color(source: &str) -> Color32 {
    match source {
        "steam" => Color32::from_rgb(138, 196, 255),
        "lutris" => Color32::from_rgb(255, 184, 112),
        "emulator" => Color32::from_rgb(220, 146, 255),
        "heroic" => Color32::from_rgb(134, 242, 218),
        "desktop" => Color32::from_rgb(188, 162, 255),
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

/// Formats uppercase titles with authentic Original Xbox wide letter feel.
#[allow(dead_code)]
pub fn xbox_caps(text: &str) -> String {
    text.to_uppercase()
}
