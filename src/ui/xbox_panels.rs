//! Reusable 2001 Original Xbox UI primitives directly inspired by video X7hRb2BXL1A:
//! - Chamfered double-bordered translucent panels with organic wire tendrils
//! - Blazing purple-lavender selected highlight bars (angled right tip, glossy bevel)
//! - Iconic curved bottom console footer with (B) VOLVER / (A) SELECCIONAR glowing orbs
//! - Dynamic symbolic 3D-feel Orbs for Settings (Speaker, CRT Monitor, Wireframe Globe, Padlock, Console)
//! - Pulsing orb-vortex screen transition effect (frames 01:22, 03:45, 04:00)

use crate::ui::theme::{
    CRIMSON_RIZE, GLASS_BORDER, GLASS_BORDER_DIM, GLASS_DARK, GLASS_PANEL, GLASS_ROW_IDLE,
    MAGENTA_GLOW, PURPLE_CORE, PURPLE_ELECTRIC, PURPLE_LIGHT, SELECT_BAR_FILL, SELECT_BAR_GLOSS,
    SELECT_BAR_RIM, SELECT_TEXT, TEXT_BRIGHT, TEXT_MUTED, TEXT_SOFT, WIRE_TENDRIL,
};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};
use std::f32::consts::TAU;

/// Builds a chamfered polygon matching the unmistakable Original Xbox beveled panel silhouette.
pub fn chamfer_poly(r: Rect, cut_tl: f32, cut_tr: f32, cut_br: f32, cut_bl: f32) -> Vec<Pos2> {
    vec![
        Pos2::new(r.left() + cut_tl, r.top()),
        Pos2::new(r.right() - cut_tr, r.top()),
        Pos2::new(r.right(), r.top() + cut_tr),
        Pos2::new(r.right(), r.bottom() - cut_br),
        Pos2::new(r.right() - cut_br, r.bottom()),
        Pos2::new(r.left() + cut_bl, r.bottom()),
        Pos2::new(r.left(), r.bottom() - cut_bl),
        Pos2::new(r.left(), r.top() + cut_tl),
    ]
}

/// Draws an authentic Original Xbox translucent double-bordered beveled panel
/// (matching frames 01:47, 02:05, 03:50, 04:25, 05:40).
pub fn draw_xbox_panel(painter: &Painter, rect: Rect, title: Option<&str>, right_meta: Option<&str>) {
    // Soft outer purple rim glow
    let outer = rect.expand(3.0);
    painter.add(Shape::convex_polygon(
        chamfer_poly(outer, 16.0, 22.0, 14.0, 16.0),
        Color32::from_rgba_unmultiplied(136, 52, 235, 32),
        Stroke::NONE,
    ));

    // Main translucent glass body
    painter.add(Shape::convex_polygon(
        chamfer_poly(rect, 14.0, 20.0, 12.0, 14.0),
        GLASS_PANEL,
        Stroke::new(1.8_f32, GLASS_BORDER),
    ));

    // Recessed dark inner screen frame (classic Xbox double-wall look!)
    let inner = rect.shrink(6.0);
    painter.add(Shape::convex_polygon(
        chamfer_poly(inner, 10.0, 15.0, 9.0, 10.0),
        GLASS_DARK,
        Stroke::new(1.0_f32, GLASS_BORDER_DIM),
    ));

    // Top-left decorative organic circuit wire accent
    let w0 = Pos2::new(rect.left() - 22.0, rect.top() + 34.0);
    let w1 = Pos2::new(rect.left() - 8.0, rect.top() + 20.0);
    let w2 = Pos2::new(rect.left() + 6.0, rect.top() + 20.0);
    painter.add(Shape::line(vec![w0, w1, w2], Stroke::new(1.4_f32, WIRE_TENDRIL)));
    painter.circle_filled(w0, 2.5, PURPLE_LIGHT);

    // Optional Xbox header tab carved into top of panel
    if let Some(t) = title {
        let header_y = rect.top() + 22.0;
        painter.text(
            Pos2::new(rect.left() + 22.0, header_y),
            Align2::LEFT_CENTER,
            t.to_uppercase(),
            FontId::monospace(17.0),
            PURPLE_LIGHT,
        );
        if let Some(meta) = right_meta {
            painter.text(
                Pos2::new(rect.right() - 24.0, header_y),
                Align2::RIGHT_CENTER,
                meta.to_uppercase(),
                FontId::monospace(11.5),
                TEXT_MUTED,
            );
        }
        // Dividing neon hairline under title
        painter.line_segment(
            [
                Pos2::new(rect.left() + 14.0, rect.top() + 38.0),
                Pos2::new(rect.right() - 16.0, rect.top() + 38.0),
            ],
            Stroke::new(1.2_f32, GLASS_BORDER_DIM),
        );
    }
}

/// Draws a sleek Original Xbox selectable list bar (like frames 02:05, 03:50, 04:05, 04:40).
/// Active item gets the blazing glossy purple-lavender tapered bar + dark bold text!
pub fn draw_xbox_menu_row(
    ui: &mut Ui,
    rect: Rect,
    id_salt: impl std::hash::Hash,
    label: &str,
    sublabel: Option<&str>,
    selected: bool,
    time: f64,
) -> Response {
    let resp = ui.interact(rect, ui.id().with(id_salt), Sense::click());
    let active = selected || resp.hovered();
    let painter = ui.painter();

    let cut_r = 12.0;
    let bar_poly = vec![
        Pos2::new(rect.left() + 4.0, rect.top()),
        Pos2::new(rect.right() - cut_r, rect.top()),
        Pos2::new(rect.right(), rect.center().y),
        Pos2::new(rect.right() - cut_r, rect.bottom()),
        Pos2::new(rect.left() + 4.0, rect.bottom()),
        Pos2::new(rect.left(), rect.bottom() - 4.0),
        Pos2::new(rect.left(), rect.top() + 4.0),
    ];

    if active {
        let pulse = 0.5 + 0.5 * (time as f32 * 4.2).sin();
        painter.rect_filled(
            rect.expand(3.5),
            6.0_f32,
            Color32::from_rgba_unmultiplied(196, 102, 255, (55.0 + pulse * 35.0) as u8),
        );
        painter.add(Shape::convex_polygon(
            bar_poly,
            SELECT_BAR_FILL,
            Stroke::new(1.8_f32, SELECT_BAR_RIM),
        ));
        // Glossy top half reflection
        let gloss = Rect::from_min_max(
            Pos2::new(rect.left() + 4.0, rect.top() + 1.5),
            Pos2::new(rect.right() - cut_r, rect.top() + rect.height() * 0.46),
        );
        painter.rect_filled(gloss, 3.0_f32, SELECT_BAR_GLOSS);
    } else {
        painter.add(Shape::convex_polygon(
            bar_poly,
            GLASS_ROW_IDLE,
            Stroke::new(1.0_f32, GLASS_BORDER_DIM),
        ));
    }

    let text_col = if active { SELECT_TEXT } else { TEXT_BRIGHT };
    let sub_col = if active {
        Color32::from_rgb(56, 16, 98)
    } else {
        TEXT_SOFT
    };

    if let Some(sub) = sublabel {
        painter.text(
            Pos2::new(rect.left() + 16.0, rect.center().y - 7.0),
            Align2::LEFT_CENTER,
            label.to_uppercase(),
            FontId::monospace(14.5),
            text_col,
        );
        painter.text(
            Pos2::new(rect.left() + 16.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            sub,
            FontId::proportional(11.0),
            sub_col,
        );
    } else {
        painter.text(
            Pos2::new(rect.left() + 16.0, rect.center().y),
            Align2::LEFT_CENTER,
            label.to_uppercase(),
            FontId::monospace(14.5),
            text_col,
        );
    }

    resp
}

/// Draws an authentic Xbox beveled action button (like YES / NO / CONNECT / CONTINUE in 01:47, 02:05, 02:45).
pub fn draw_xbox_button(
    ui: &mut Ui,
    rect: Rect,
    id_salt: impl std::hash::Hash,
    label: &str,
    primary: bool,
) -> Response {
    let resp = ui.interact(rect, ui.id().with(id_salt), Sense::click());
    let active = primary || resp.hovered();
    let painter = ui.painter();

    let poly = chamfer_poly(rect, 7.0, 7.0, 7.0, 7.0);
    if active {
        if resp.hovered() {
            painter.rect_filled(
                rect.expand(3.0),
                6.0_f32,
                Color32::from_rgba_unmultiplied(208, 122, 255, 72),
            );
        }
        painter.add(Shape::convex_polygon(
            poly,
            if resp.hovered() {
                PURPLE_LIGHT
            } else {
                SELECT_BAR_FILL
            },
            Stroke::new(1.6_f32, Color32::WHITE),
        ));
    } else {
        painter.add(Shape::convex_polygon(
            poly,
            Color32::from_rgba_unmultiplied(30, 10, 58, 210),
            Stroke::new(1.3_f32, GLASS_BORDER),
        ));
    }

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label.to_uppercase(),
        FontId::monospace(12.5),
        if active { SELECT_TEXT } else { TEXT_BRIGHT },
    );

    resp
}

/// Iconic curved bottom console footer seen in EVERY screen of the Original Xbox video!
/// Returns (back_clicked, select_clicked, x_clicked, y_clicked).
pub fn draw_xbox_footer(
    ui: &mut Ui,
    viewport: Rect,
    show_back: bool,
    select_label: Option<&str>,
    x_label: Option<&str>,
    y_label: Option<&str>,
) -> (bool, bool, bool, bool) {
    let painter = ui.painter();
    let mut back_clicked = false;
    let mut select_clicked = false;
    let mut x_clicked = false;
    let mut y_clicked = false;

    let base_y = viewport.bottom() - 34.0;
    let arc_col = Color32::from_rgba_unmultiplied(178, 112, 255, 110);

    // Sweeping curved wire arcs from bottom corners (exact Xbox signature!)
    if show_back {
        let mut pts = Vec::with_capacity(20);
        for i in 0..=18 {
            let k = i as f32 / 18.0;
            let x = viewport.left() + 26.0 + k * 250.0;
            let y = viewport.bottom() + 18.0 - (k * std::f32::consts::PI).sin() * 64.0;
            pts.push(Pos2::new(x, y));
        }
        painter.add(Shape::line(pts, Stroke::new(1.4_f32, arc_col)));

        let b_center = Pos2::new(viewport.left() + 160.0, base_y);
        let hit = Rect::from_center_size(Pos2::new(b_center.x - 16.0, b_center.y), Vec2::new(136.0, 36.0));
        let resp = ui.interact(hit, ui.id().with("footer_back_b"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            back_clicked = true;
        }
        draw_button_orb(painter, b_center, "B", CRIMSON_RIZE, hov);
        painter.text(
            Pos2::new(b_center.x - 24.0, b_center.y),
            Align2::RIGHT_CENTER,
            "VOLVER",
            FontId::monospace(12.5),
            if hov { Color32::WHITE } else { TEXT_SOFT },
        );
    }

    if let Some(lbl) = select_label {
        let mut pts = Vec::with_capacity(20);
        for i in 0..=18 {
            let k = i as f32 / 18.0;
            let x = viewport.right() - 276.0 + k * 250.0;
            let y = viewport.bottom() + 18.0 - (k * std::f32::consts::PI).sin() * 64.0;
            pts.push(Pos2::new(x, y));
        }
        painter.add(Shape::line(pts, Stroke::new(1.4_f32, arc_col)));

        let a_center = Pos2::new(viewport.right() - 185.0, base_y);
        let hit = Rect::from_center_size(Pos2::new(a_center.x + 36.0, a_center.y), Vec2::new(165.0, 36.0));
        let resp = ui.interact(hit, ui.id().with("footer_select_a"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            select_clicked = true;
        }
        draw_button_orb(painter, a_center, "A", PURPLE_ELECTRIC, hov);
        painter.text(
            Pos2::new(a_center.x + 24.0, a_center.y),
            Align2::LEFT_CENTER,
            lbl.to_uppercase(),
            FontId::monospace(12.5),
            if hov { Color32::WHITE } else { TEXT_SOFT },
        );
    }

    // Center-bottom optional (X) and (Y) prompt orbs
    let mut mid_x = viewport.center().x - 85.0;
    if let Some(lbl) = x_label {
        let c = Pos2::new(mid_x, base_y);
        let hit = Rect::from_center_size(Pos2::new(c.x + 42.0, c.y), Vec2::new(140.0, 32.0));
        let resp = ui.interact(hit, ui.id().with("footer_x_btn"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            x_clicked = true;
        }
        draw_button_orb(painter, c, "X", Color32::from_rgb(122, 186, 255), hov);
        painter.text(
            Pos2::new(c.x + 22.0, c.y),
            Align2::LEFT_CENTER,
            lbl.to_uppercase(),
            FontId::monospace(11.5),
            if hov { Color32::WHITE } else { TEXT_MUTED },
        );
        mid_x += 170.0;
    }

    if let Some(lbl) = y_label {
        let c = Pos2::new(mid_x, base_y);
        let hit = Rect::from_center_size(Pos2::new(c.x + 42.0, c.y), Vec2::new(140.0, 32.0));
        let resp = ui.interact(hit, ui.id().with("footer_y_btn"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            y_clicked = true;
        }
        draw_button_orb(painter, c, "Y", Color32::from_rgb(248, 206, 114), hov);
        painter.text(
            Pos2::new(c.x + 22.0, c.y),
            Align2::LEFT_CENTER,
            lbl.to_uppercase(),
            FontId::monospace(11.5),
            if hov { Color32::WHITE } else { TEXT_MUTED },
        );
    }

    (back_clicked, select_clicked, x_clicked, y_clicked)
}

fn draw_button_orb(painter: &Painter, center: Pos2, letter: &str, accent: Color32, hovered: bool) {
    let r = if hovered { 15.0 } else { 13.5 };
    painter.circle_filled(
        center,
        r + 5.0,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), if hovered { 85 } else { 42 }),
    );
    painter.circle_filled(center, r, Color32::from_rgba_unmultiplied(28, 10, 56, 230));
    painter.circle_filled(
        Pos2::new(center.x - 2.5, center.y - 2.5),
        r * 0.65,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 155),
    );
    painter.circle_stroke(
        center,
        r,
        Stroke::new(1.8_f32, if hovered { Color32::WHITE } else { accent }),
    );
    painter.text(
        center,
        Align2::CENTER_CENTER,
        letter,
        FontId::monospace(13.0),
        Color32::WHITE,
    );
}

/// Draws a glowing translucent Xbox glass orb shell (used in Sources, Emulators, and Settings subscreens).
pub fn draw_translucent_orb_shell(painter: &Painter, center: Pos2, radius: f32, time: f64, core_tint: Color32) {
    let t = time as f32;
    let r = radius * (1.0 + 0.015 * (t * 1.9).sin());

    // Soft atmospheric bloom
    for i in (1..=5).rev() {
        let k = i as f32 / 5.0;
        painter.circle_filled(
            center,
            r * (1.0 + k * 0.45),
            Color32::from_rgba_unmultiplied(core_tint.r(), core_tint.g(), core_tint.b(), ((1.0 - k) * 40.0 + 6.0) as u8),
        );
    }

    // Layered organic translucent glass petals/capsules (exact 2001 Xbox orb look!)
    for p in 0..3 {
        let ang = t * (0.28 + p as f32 * 0.12) + p as f32 * 2.1;
        let ox = center.x + ang.cos() * r * 0.16;
        let oy = center.y + ang.sin() * r * 0.16;
        painter.circle_stroke(
            Pos2::new(ox, oy),
            r * 0.96,
            Stroke::new(
                4.5_f32,
                Color32::from_rgba_unmultiplied(198, 134, 255, 42),
            ),
        );
    }

    // Core liquid sphere
    painter.circle_filled(center, r, Color32::from_rgba_unmultiplied(20, 6, 42, 224));
    painter.circle_filled(
        center,
        r * 0.84,
        Color32::from_rgba_unmultiplied(core_tint.r(), core_tint.g(), core_tint.b(), 65),
    );
    painter.circle_stroke(center, r, Stroke::new(2.2_f32, GLASS_BORDER));
    painter.circle_stroke(
        center,
        r - 4.0,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(245, 232, 255, 95)),
    );

    // Glossy glass crescent
    let mut gloss = Vec::with_capacity(14);
    for i in 0..=12 {
        let a = -2.55 + (i as f32 / 12.0) * 1.2;
        gloss.push(Pos2::new(
            center.x + a.cos() * r * 0.84,
            center.y + a.sin() * r * 0.84,
        ));
    }
    painter.add(Shape::line(
        gloss,
        Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(255, 244, 255, 88)),
    ));
}

#[derive(Clone, Copy)]
pub enum SettingsOrbIcon {
    Audio,
    VideoCrt,
    GlobeCovers,
    Vault,
    SystemInfo,
}

/// Draws the dynamic symbolic icon inside the Settings Orb (exact homage to video frames 03:30, 04:05, 04:10, 04:50, 05:40!).
pub fn draw_settings_orb_icon(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    icon: SettingsOrbIcon,
    status_badge: &str,
    time: f64,
) {
    draw_translucent_orb_shell(painter, center, radius, time, PURPLE_CORE);
    let t = time as f32;
    let hi = PURPLE_LIGHT;
    let mid = PURPLE_ELECTRIC;

    match icon {
        SettingsOrbIcon::Audio => {
            // Dual speaker cones like frame 04:05!
            for side in [-1.0_f32, 1.0_f32] {
                let c = Pos2::new(center.x + side * radius * 0.30, center.y);
                let sr = radius * 0.30;
                painter.circle_filled(c, sr, Color32::from_rgba_unmultiplied(46, 16, 86, 220));
                painter.circle_stroke(c, sr, Stroke::new(2.4_f32, hi));
                let pulse = (t * 5.0).sin() * 2.2;
                painter.circle_stroke(c, sr * 0.58 + pulse, Stroke::new(1.8_f32, mid));
                painter.circle_filled(c, sr * 0.24, hi);
            }
        }
        SettingsOrbIcon::VideoCrt => {
            // Retro CRT monitor silhouette like frame 04:10!
            let w = radius * 1.02;
            let h = radius * 0.74;
            let body = Rect::from_center_size(center, Vec2::new(w, h));
            painter.rect_filled(body, 8.0_f32, Color32::from_rgba_unmultiplied(36, 12, 68, 235));
            painter.rect_stroke(body, 8.0_f32, Stroke::new(2.2_f32, hi), egui::StrokeKind::Inside);
            let screen = body.shrink2(Vec2::new(10.0, 9.0));
            painter.rect_filled(screen, 4.0_f32, Color32::from_rgba_unmultiplied(128, 48, 228, 120));
            painter.rect_stroke(screen, 4.0_f32, Stroke::new(1.4_f32, Color32::WHITE), egui::StrokeKind::Inside);
            // Animated scan bar inside mini CRT
            let sy = screen.top() + ((t * 0.5).fract()) * screen.height();
            painter.line_segment(
                [Pos2::new(screen.left() + 2.0, sy), Pos2::new(screen.right() - 2.0, sy)],
                Stroke::new(2.0_f32, hi),
            );
        }
        SettingsOrbIcon::GlobeCovers => {
            // Rotating wireframe globe like frame 03:30 / 03:55!
            let gr = radius * 0.62;
            painter.circle_stroke(center, gr, Stroke::new(2.0_f32, hi));
            // Equator + parallels
            for dy in [-0.45_f32, 0.0, 0.45] {
                let y = center.y + dy * gr;
                let rx = (gr * gr - (dy * gr).powi(2)).max(0.0).sqrt();
                painter.line_segment(
                    [Pos2::new(center.x - rx, y), Pos2::new(center.x + rx, y)],
                    Stroke::new(if dy == 0.0 { 2.0_f32 } else { 1.2_f32 }, mid),
                );
            }
            // Rotating meridian ellipses
            for m in 0..3 {
                let phase = t * 0.7 + m as f32 * 1.05;
                let rx = (phase.cos().abs() * gr).max(4.0);
                let mut pts = Vec::with_capacity(28);
                for i in 0..=26 {
                    let a = (i as f32 / 26.0) * TAU;
                    pts.push(Pos2::new(center.x + a.cos() * rx, center.y + a.sin() * gr));
                }
                painter.add(Shape::line(pts, Stroke::new(1.4_f32, hi)));
            }
        }
        SettingsOrbIcon::Vault => {
            // Glowing padlock like frame 04:50!
            let bw = radius * 0.68;
            let bh = radius * 0.56;
            let body = Rect::from_center_size(Pos2::new(center.x, center.y + radius * 0.14), Vec2::new(bw, bh));
            // Shackle arc
            let mut shackle = Vec::with_capacity(18);
            let sr = bw * 0.34;
            for i in 0..=16 {
                let a = std::f32::consts::PI + (i as f32 / 16.0) * std::f32::consts::PI;
                shackle.push(Pos2::new(center.x + a.cos() * sr, body.top() + a.sin() * sr));
            }
            painter.add(Shape::line(shackle, Stroke::new(5.0_f32, hi)));
            painter.rect_filled(body, 6.0_f32, Color32::from_rgba_unmultiplied(64, 24, 122, 235));
            painter.rect_stroke(body, 6.0_f32, Stroke::new(2.2_f32, hi), egui::StrokeKind::Inside);
            painter.circle_filled(body.center(), 7.0, MAGENTA_GLOW);
        }
        SettingsOrbIcon::SystemInfo => {
            // Stylized X-console cube like frame 05:40!
            let w = radius * 0.96;
            let h = radius * 0.52;
            let r = Rect::from_center_size(center, Vec2::new(w, h));
            let poly = chamfer_poly(r, 12.0, 12.0, 8.0, 8.0);
            painter.add(Shape::convex_polygon(
                poly,
                Color32::from_rgba_unmultiplied(54, 18, 108, 225),
                Stroke::new(2.0_f32, hi),
            ));
            painter.line_segment(
                [Pos2::new(r.left() + 12.0, r.top() + 8.0), Pos2::new(r.right() - 12.0, r.bottom() - 8.0)],
                Stroke::new(2.2_f32, PURPLE_ELECTRIC),
            );
            painter.line_segment(
                [Pos2::new(r.right() - 12.0, r.top() + 8.0), Pos2::new(r.left() + 12.0, r.bottom() - 8.0)],
                Stroke::new(2.2_f32, PURPLE_ELECTRIC),
            );
            painter.circle_filled(center, 11.0, CRIMSON_RIZE);
            painter.circle_stroke(center, 11.0, Stroke::new(1.8_f32, Color32::WHITE));
        }
    }

    // Iconic trapezoid status badge directly beneath the Settings Orb (exact homage to 03:50 / 04:40 / 04:50!)
    let badge_w = radius * 1.48;
    let badge_h = 30.0;
    let bx = center.x;
    let by = center.y + radius + 24.0;
    let trap = vec![
        Pos2::new(bx - badge_w * 0.50, by - badge_h * 0.5),
        Pos2::new(bx + badge_w * 0.50, by - badge_h * 0.5),
        Pos2::new(bx + badge_w * 0.40, by + badge_h * 0.5),
        Pos2::new(bx - badge_w * 0.40, by + badge_h * 0.5),
    ];
    painter.add(Shape::convex_polygon(
        trap,
        Color32::from_rgba_unmultiplied(36, 12, 72, 205),
        Stroke::new(1.3_f32, GLASS_BORDER),
    ));
    painter.text(
        Pos2::new(bx, by),
        Align2::CENTER_CENTER,
        status_badge.to_uppercase(),
        FontId::monospace(12.0),
        PURPLE_LIGHT,
    );
}

/// Clean subtle dark CRT fade when changing screens (NO expanding purple circles!).
#[allow(dead_code)]
pub fn draw_orb_transition_overlay(painter: &Painter, rect: Rect, progress: f32) {
    if progress <= 0.0 || progress >= 1.0 {
        return;
    }
    let intensity = (progress * std::f32::consts::PI).sin();
    painter.rect_filled(
        rect,
        0.0_f32,
        Color32::from_rgba_unmultiplied(5, 1, 12, (intensity * 115.0) as u8),
    );
}
