//! OptiX v2.0 Precision Y2K Optical Hardware UI Primitives:
//! - Smoked obsidian glass panels with crisp white L-bracket corner reticles (zero bulky outlines!)
//! - Calibrated 360° optical micrometer lens rings (REPLACES all chunky 5-ring purple bullseye circles!)
//! - Laser-indexed selectable blades with crimson diode indicator & glossy white-lavender active sweep
//! - Iconic curved Xbox console bottom footer with crisp (B) / (A) / (X) / (Y) hardware buttons

use crate::ui::theme::{
    CRIMSON_RIZE, GLASS_BORDER, GLASS_BORDER_DIM, GLASS_DARK, GLASS_PANEL, GLASS_ROW_IDLE,
    MAGENTA_GLOW, OPTICAL_CYAN, PURPLE_CORE, PURPLE_ELECTRIC, PURPLE_LIGHT, SELECT_BAR_FILL,
    SELECT_BAR_GLOSS, SELECT_BAR_RIM, SELECT_TEXT, TEXT_BRIGHT, TEXT_MUTED, TEXT_SOFT,
    WIRE_TENDRIL,
};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};
use std::f32::consts::TAU;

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

/// Draws crisp Y2K technical corner L-brackets around a rect.
fn draw_corner_brackets(painter: &Painter, r: Rect, len: f32, col: Color32) {
    let st = Stroke::new(1.5_f32, col);
    // Top-left
    painter.line_segment([r.left_top(), Pos2::new(r.left() + len, r.top())], st);
    painter.line_segment([r.left_top(), Pos2::new(r.left(), r.top() + len)], st);
    // Top-right
    painter.line_segment([r.right_top(), Pos2::new(r.right() - len, r.top())], st);
    painter.line_segment([r.right_top(), Pos2::new(r.right(), r.top() + len)], st);
    // Bottom-left
    painter.line_segment([r.left_bottom(), Pos2::new(r.left() + len, r.bottom())], st);
    painter.line_segment([r.left_bottom(), Pos2::new(r.left(), r.bottom() - len)], st);
    // Bottom-right
    painter.line_segment([r.right_bottom(), Pos2::new(r.right() - len, r.bottom())], st);
    painter.line_segment([r.right_bottom(), Pos2::new(r.right(), r.bottom() - len)], st);
}

/// Precision Y2K smoked-obsidian hardware panel with crisp hairline wall & bright corner brackets.
pub fn draw_xbox_panel(
    painter: &Painter,
    rect: Rect,
    title: Option<&str>,
    right_meta: Option<&str>,
) {
    // Smoked dark glass body
    painter.add(Shape::convex_polygon(
        chamfer_poly(rect, 8.0, 16.0, 8.0, 8.0),
        GLASS_PANEL,
        Stroke::new(1.1_f32, GLASS_BORDER),
    ));

    // Recessed inner screen hairline
    let inner = rect.shrink(4.0);
    painter.add(Shape::convex_polygon(
        chamfer_poly(inner, 6.0, 12.0, 6.0, 6.0),
        GLASS_DARK,
        Stroke::new(0.9_f32, GLASS_BORDER_DIM),
    ));

    // Crisp white/lavender Y2K optical corner L-brackets
    draw_corner_brackets(
        painter,
        rect.expand(2.0),
        10.0,
        Color32::from_rgba_unmultiplied(240, 224, 255, 165),
    );

    if let Some(t) = title {
        let header_y = rect.top() + 21.0;
        // Crimson Rize diode indicator next to panel title
        painter.circle_filled(Pos2::new(rect.left() + 18.0, header_y), 3.0, CRIMSON_RIZE);
        painter.text(
            Pos2::new(rect.left() + 28.0, header_y),
            Align2::LEFT_CENTER,
            t.to_uppercase(),
            FontId::monospace(14.5),
            PURPLE_LIGHT,
        );
        if let Some(meta) = right_meta {
            painter.text(
                Pos2::new(rect.right() - 22.0, header_y),
                Align2::RIGHT_CENTER,
                meta.to_uppercase(),
                FontId::monospace(10.5),
                OPTICAL_CYAN,
            );
        }
        painter.line_segment(
            [
                Pos2::new(rect.left() + 12.0, rect.top() + 36.0),
                Pos2::new(rect.right() - 14.0, rect.top() + 36.0),
            ],
            Stroke::new(1.0_f32, GLASS_BORDER_DIM),
        );
    }
}

/// Precision Y2K selectable row with glowing laser accent bar on the left when active.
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

    let cut_r = 10.0;
    let bar_poly = vec![
        Pos2::new(rect.left(), rect.top()),
        Pos2::new(rect.right() - cut_r, rect.top()),
        Pos2::new(rect.right(), rect.center().y),
        Pos2::new(rect.right() - cut_r, rect.bottom()),
        Pos2::new(rect.left(), rect.bottom()),
    ];

    if active {
        let pulse = 0.5 + 0.5 * (time as f32 * 4.0).sin();
        painter.add(Shape::convex_polygon(
            bar_poly,
            SELECT_BAR_FILL,
            Stroke::new(1.2_f32, SELECT_BAR_RIM),
        ));
        let gloss = Rect::from_min_max(
            Pos2::new(rect.left() + 4.0, rect.top() + 1.0),
            Pos2::new(rect.right() - cut_r, rect.top() + rect.height() * 0.42),
        );
        painter.rect_filled(gloss, 1.0_f32, SELECT_BAR_GLOSS);
        // Crimson laser edge marker on left
        painter.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(4.0, rect.height())),
            0.0_f32,
            Color32::from_rgba_unmultiplied(
                CRIMSON_RIZE.r(),
                CRIMSON_RIZE.g(),
                CRIMSON_RIZE.b(),
                (190.0 + pulse * 65.0) as u8,
            ),
        );
    } else {
        painter.add(Shape::convex_polygon(
            bar_poly,
            GLASS_ROW_IDLE,
            Stroke::new(0.9_f32, GLASS_BORDER_DIM),
        ));
    }

    let text_col = if active { SELECT_TEXT } else { TEXT_BRIGHT };
    let sub_col = if active {
        Color32::from_rgb(56, 18, 98)
    } else {
        TEXT_SOFT
    };

    if let Some(sub) = sublabel {
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.center().y - 7.0),
            Align2::LEFT_CENTER,
            label.to_uppercase(),
            FontId::monospace(13.5),
            text_col,
        );
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.center().y + 9.0),
            Align2::LEFT_CENTER,
            sub,
            FontId::monospace(10.0),
            sub_col,
        );
    } else {
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.center().y),
            Align2::LEFT_CENTER,
            label.to_uppercase(),
            FontId::monospace(13.5),
            text_col,
        );
    }

    resp
}

/// Crisp Y2K optical hardware button.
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

    let poly = chamfer_poly(rect, 5.0, 5.0, 5.0, 5.0);
    if active {
        painter.add(Shape::convex_polygon(
            poly,
            if resp.hovered() {
                Color32::WHITE
            } else {
                SELECT_BAR_FILL
            },
            Stroke::new(1.3_f32, Color32::WHITE),
        ));
    } else {
        painter.add(Shape::convex_polygon(
            poly,
            Color32::from_rgba_unmultiplied(18, 7, 36, 215),
            Stroke::new(1.0_f32, GLASS_BORDER),
        ));
    }

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label.to_uppercase(),
        FontId::monospace(11.5),
        if active { SELECT_TEXT } else { TEXT_BRIGHT },
    );

    resp
}

/// Curved console bottom footer with crisp hardware button prompts.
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

    let base_y = viewport.bottom() - 32.0;
    let arc_col = Color32::from_rgba_unmultiplied(166, 108, 240, 96);

    if show_back {
        let mut pts = Vec::with_capacity(20);
        for i in 0..=18 {
            let k = i as f32 / 18.0;
            let x = viewport.left() + 24.0 + k * 235.0;
            let y = viewport.bottom() + 18.0 - (k * std::f32::consts::PI).sin() * 60.0;
            pts.push(Pos2::new(x, y));
        }
        painter.add(Shape::line(pts, Stroke::new(1.2_f32, arc_col)));

        let b_center = Pos2::new(viewport.left() + 148.0, base_y);
        let hit = Rect::from_center_size(Pos2::new(b_center.x - 16.0, b_center.y), Vec2::new(132.0, 34.0));
        let resp = ui.interact(hit, ui.id().with("footer_back_b"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            back_clicked = true;
        }
        draw_button_orb(painter, b_center, "B", CRIMSON_RIZE, hov);
        painter.text(
            Pos2::new(b_center.x - 22.0, b_center.y),
            Align2::RIGHT_CENTER,
            "VOLVER",
            FontId::monospace(11.5),
            if hov { Color32::WHITE } else { TEXT_SOFT },
        );
    }

    if let Some(lbl) = select_label {
        let mut pts = Vec::with_capacity(20);
        for i in 0..=18 {
            let k = i as f32 / 18.0;
            let x = viewport.right() - 259.0 + k * 235.0;
            let y = viewport.bottom() + 18.0 - (k * std::f32::consts::PI).sin() * 60.0;
            pts.push(Pos2::new(x, y));
        }
        painter.add(Shape::line(pts, Stroke::new(1.2_f32, arc_col)));

        let a_center = Pos2::new(viewport.right() - 178.0, base_y);
        let hit = Rect::from_center_size(Pos2::new(a_center.x + 36.0, a_center.y), Vec2::new(165.0, 34.0));
        let resp = ui.interact(hit, ui.id().with("footer_select_a"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            select_clicked = true;
        }
        draw_button_orb(painter, a_center, "A", PURPLE_ELECTRIC, hov);
        painter.text(
            Pos2::new(a_center.x + 22.0, a_center.y),
            Align2::LEFT_CENTER,
            lbl.to_uppercase(),
            FontId::monospace(11.5),
            if hov { Color32::WHITE } else { TEXT_SOFT },
        );
    }

    let mut mid_x = viewport.center().x - 82.0;
    if let Some(lbl) = x_label {
        let c = Pos2::new(mid_x, base_y);
        let hit = Rect::from_center_size(Pos2::new(c.x + 42.0, c.y), Vec2::new(136.0, 32.0));
        let resp = ui.interact(hit, ui.id().with("footer_x_btn"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            x_clicked = true;
        }
        draw_button_orb(painter, c, "X", OPTICAL_CYAN, hov);
        painter.text(
            Pos2::new(c.x + 20.0, c.y),
            Align2::LEFT_CENTER,
            lbl.to_uppercase(),
            FontId::monospace(11.0),
            if hov { Color32::WHITE } else { TEXT_MUTED },
        );
        mid_x += 164.0;
    }

    if let Some(lbl) = y_label {
        let c = Pos2::new(mid_x, base_y);
        let hit = Rect::from_center_size(Pos2::new(c.x + 42.0, c.y), Vec2::new(136.0, 32.0));
        let resp = ui.interact(hit, ui.id().with("footer_y_btn"), Sense::click());
        let hov = resp.hovered();
        if resp.clicked() {
            y_clicked = true;
        }
        draw_button_orb(painter, c, "Y", Color32::from_rgb(248, 206, 114), hov);
        painter.text(
            Pos2::new(c.x + 20.0, c.y),
            Align2::LEFT_CENTER,
            lbl.to_uppercase(),
            FontId::monospace(11.0),
            if hov { Color32::WHITE } else { TEXT_MUTED },
        );
    }

    (back_clicked, select_clicked, x_clicked, y_clicked)
}

fn draw_button_orb(painter: &Painter, center: Pos2, letter: &str, accent: Color32, hovered: bool) {
    let r = if hovered { 13.5 } else { 12.0 };
    painter.circle_filled(center, r, Color32::from_rgba_unmultiplied(14, 5, 28, 238));
    painter.circle_stroke(
        center,
        r,
        Stroke::new(1.5_f32, if hovered { Color32::WHITE } else { accent }),
    );
    painter.circle_stroke(
        center,
        r + 3.0,
        Stroke::new(
            0.8_f32,
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), if hovered { 165 } else { 72 }),
        ),
    );
    painter.text(
        center,
        Align2::CENTER_CENTER,
        letter,
        FontId::monospace(12.0),
        if hovered { Color32::WHITE } else { accent },
    );
}

/// Precision Y2K Calibrated 360° Optical Lens Assembly (ZERO chunky stacked bullseye circles!).
/// Used cleanly in Emulators, Sources, Details, and Settings.
pub fn draw_translucent_orb_shell(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    time: f64,
    accent: Color32,
) {
    let t = time as f32;

    // 1. Smoked dark circular optical aperture (single clean dark glass core, zero bullseye banding!)
    painter.circle_filled(
        center,
        radius * 0.96,
        Color32::from_rgba_unmultiplied(9, 3, 20, 215),
    );

    // 2. Crisp razor-thin inner & outer calibrated bezel rings
    painter.circle_stroke(
        center,
        radius * 0.96,
        Stroke::new(1.4_f32, GLASS_BORDER),
    );
    painter.circle_stroke(
        center,
        radius * 1.07,
        Stroke::new(
            0.9_f32,
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 105),
        ),
    );

    // 3. 360° precision micrometer degree ticks rotating slowly around the optical housing!
    let tick_count = 48usize;
    let rot_offset = t * 0.14;
    for i in 0..tick_count {
        let a = rot_offset + (i as f32 / tick_count as f32) * TAU;
        let major = i % 6 == 0;
        let r0 = radius * 1.01;
        let r1 = radius * if major { 1.11 } else { 1.055 };
        let col = if major {
            Color32::from_rgba_unmultiplied(242, 224, 255, 165)
        } else {
            Color32::from_rgba_unmultiplied(166, 112, 240, 88)
        };
        painter.line_segment(
            [
                Pos2::new(center.x + a.cos() * r0, center.y + a.sin() * r0),
                Pos2::new(center.x + a.cos() * r1, center.y + a.sin() * r1),
            ],
            Stroke::new(if major { 1.4_f32 } else { 0.9_f32 }, col),
        );
    }

    // 4. Two opposing rotating vernier laser arcs hugging the rim
    for side in 0..2 {
        let start = -t * 0.35 + side as f32 * std::f32::consts::PI;
        let mut pts = Vec::with_capacity(18);
        for s in 0..=16 {
            let a = start + (s as f32 / 16.0) * 0.85;
            pts.push(Pos2::new(
                center.x + a.cos() * (radius * 1.14),
                center.y + a.sin() * (radius * 1.14),
            ));
        }
        painter.add(Shape::line(
            pts,
            Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 195)),
        ));
    }

    // 5. Four cardinal registration crosshairs outside the lens
    let cross_r = radius * 1.22;
    let c_col = Color32::from_rgba_unmultiplied(238, 218, 255, 96);
    for a in [0.0_f32, std::f32::consts::FRAC_PI_2, std::f32::consts::PI, 3.0 * std::f32::consts::FRAC_PI_2] {
        let p = Pos2::new(center.x + a.cos() * cross_r, center.y + a.sin() * cross_r);
        painter.line_segment([Pos2::new(p.x - 5.0, p.y), Pos2::new(p.x + 5.0, p.y)], Stroke::new(1.0_f32, c_col));
        painter.line_segment([Pos2::new(p.x, p.y - 5.0), Pos2::new(p.x, p.y + 5.0)], Stroke::new(1.0_f32, c_col));
    }
}

#[derive(Clone, Copy)]
pub enum SettingsOrbIcon {
    Audio,
    VideoCrt,
    GlobeCovers,
    Vault,
    SystemInfo,
}

/// Precision Y2K Optical Settings Lens + Dynamic Symbolic Icon + Trapezoid Readout Badge.
pub fn draw_settings_orb_icon(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    icon: SettingsOrbIcon,
    status_badge: &str,
    time: f64,
) {
    draw_translucent_orb_shell(painter, center, radius, time, PURPLE_ELECTRIC);
    let t = time as f32;
    let hi = PURPLE_LIGHT;
    let mid = PURPLE_ELECTRIC;

    match icon {
        SettingsOrbIcon::Audio => {
            for side in [-1.0_f32, 1.0_f32] {
                let c = Pos2::new(center.x + side * radius * 0.30, center.y);
                let sr = radius * 0.28;
                painter.circle_filled(c, sr, Color32::from_rgba_unmultiplied(24, 9, 48, 230));
                painter.circle_stroke(c, sr, Stroke::new(2.0_f32, hi));
                let pulse = (t * 4.5).sin() * 2.0;
                painter.circle_stroke(c, sr * 0.56 + pulse, Stroke::new(1.4_f32, mid));
                painter.circle_filled(c, sr * 0.20, CRIMSON_RIZE);
            }
        }
        SettingsOrbIcon::VideoCrt => {
            let w = radius * 0.96;
            let h = radius * 0.68;
            let body = Rect::from_center_size(center, Vec2::new(w, h));
            painter.rect_filled(body, 5.0_f32, Color32::from_rgba_unmultiplied(20, 7, 42, 235));
            painter.rect_stroke(body, 5.0_f32, Stroke::new(1.8_f32, hi), egui::StrokeKind::Inside);
            let screen = body.shrink2(Vec2::new(9.0, 8.0));
            painter.rect_filled(screen, 2.0_f32, Color32::from_rgba_unmultiplied(92, 34, 178, 95));
            painter.rect_stroke(screen, 2.0_f32, Stroke::new(1.2_f32, Color32::WHITE), egui::StrokeKind::Inside);
            let sy = screen.top() + ((t * 0.45).fract()) * screen.height();
            painter.line_segment(
                [Pos2::new(screen.left() + 2.0, sy), Pos2::new(screen.right() - 2.0, sy)],
                Stroke::new(1.8_f32, OPTICAL_CYAN),
            );
        }
        SettingsOrbIcon::GlobeCovers => {
            let gr = radius * 0.56;
            painter.circle_stroke(center, gr, Stroke::new(1.8_f32, hi));
            for dy in [-0.45_f32, 0.0, 0.45] {
                let y = center.y + dy * gr;
                let rx = (gr * gr - (dy * gr).powi(2)).max(0.0).sqrt();
                painter.line_segment(
                    [Pos2::new(center.x - rx, y), Pos2::new(center.x + rx, y)],
                    Stroke::new(if dy == 0.0 { 1.6_f32 } else { 1.0_f32 }, mid),
                );
            }
            for m in 0..3 {
                let phase = t * 0.65 + m as f32 * 1.05;
                let rx = (phase.cos().abs() * gr).max(4.0);
                let mut pts = Vec::with_capacity(28);
                for i in 0..=26 {
                    let a = (i as f32 / 26.0) * TAU;
                    pts.push(Pos2::new(center.x + a.cos() * rx, center.y + a.sin() * gr));
                }
                painter.add(Shape::line(pts, Stroke::new(1.2_f32, hi)));
            }
        }
        SettingsOrbIcon::Vault => {
            let bw = radius * 0.62;
            let bh = radius * 0.50;
            let body = Rect::from_center_size(Pos2::new(center.x, center.y + radius * 0.14), Vec2::new(bw, bh));
            let mut shackle = Vec::with_capacity(18);
            let sr = bw * 0.34;
            for i in 0..=16 {
                let a = std::f32::consts::PI + (i as f32 / 16.0) * std::f32::consts::PI;
                shackle.push(Pos2::new(center.x + a.cos() * sr, body.top() + a.sin() * sr));
            }
            painter.add(Shape::line(shackle, Stroke::new(4.0_f32, hi)));
            painter.rect_filled(body, 4.0_f32, Color32::from_rgba_unmultiplied(32, 12, 64, 235));
            painter.rect_stroke(body, 4.0_f32, Stroke::new(1.8_f32, hi), egui::StrokeKind::Inside);
            painter.circle_filled(body.center(), 6.0, CRIMSON_RIZE);
        }
        SettingsOrbIcon::SystemInfo => {
            let w = radius * 0.90;
            let h = radius * 0.48;
            let r = Rect::from_center_size(center, Vec2::new(w, h));
            let poly = chamfer_poly(r, 10.0, 10.0, 6.0, 6.0);
            painter.add(Shape::convex_polygon(
                poly,
                Color32::from_rgba_unmultiplied(28, 10, 56, 228),
                Stroke::new(1.6_f32, hi),
            ));
            painter.line_segment(
                [Pos2::new(r.left() + 10.0, r.top() + 8.0), Pos2::new(r.right() - 10.0, r.bottom() - 8.0)],
                Stroke::new(1.8_f32, PURPLE_CORE),
            );
            painter.line_segment(
                [Pos2::new(r.right() - 10.0, r.top() + 8.0), Pos2::new(r.left() + 10.0, r.bottom() - 8.0)],
                Stroke::new(1.8_f32, PURPLE_CORE),
            );
            painter.circle_filled(center, 9.0, CRIMSON_RIZE);
            painter.circle_stroke(center, 9.0, Stroke::new(1.4_f32, Color32::WHITE));
        }
    }

    // Crisp trapezoid telemetry badge directly below the optical lens
    let badge_w = radius * 1.44;
    let badge_h = 28.0;
    let bx = center.x;
    let by = center.y + radius * 1.32;
    let trap = vec![
        Pos2::new(bx - badge_w * 0.50, by - badge_h * 0.5),
        Pos2::new(bx + badge_w * 0.50, by - badge_h * 0.5),
        Pos2::new(bx + badge_w * 0.42, by + badge_h * 0.5),
        Pos2::new(bx - badge_w * 0.42, by + badge_h * 0.5),
    ];
    painter.add(Shape::convex_polygon(
        trap,
        GLASS_DARK,
        Stroke::new(1.1_f32, GLASS_BORDER),
    ));
    painter.text(
        Pos2::new(bx, by),
        Align2::CENTER_CENTER,
        status_badge.to_uppercase(),
        FontId::monospace(11.5),
        PURPLE_LIGHT,
    );
}

/// Clean subtle dark CRT fade when changing screens (zero circles!).
pub fn draw_orb_transition_overlay(painter: &Painter, rect: Rect, progress: f32) {
    if progress <= 0.0 || progress >= 1.0 {
        return;
    }
    let intensity = (progress * std::f32::consts::PI).sin();
    painter.rect_filled(
        rect,
        0.0_f32,
        Color32::from_rgba_unmultiplied(4, 1, 10, (intensity * 110.0) as u8),
    );
}

/// Keep MAGENTA_GLOW/WIRE_TENDRIL cleanly referenced for callers
#[allow(dead_code)]
pub fn draw_laser_connector(painter: &Painter, from: Pos2, to: Pos2) {
    painter.line_segment([from, to], Stroke::new(1.2_f32, WIRE_TENDRIL));
    painter.circle_filled(to, 3.0, MAGENTA_GLOW);
}
