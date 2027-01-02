//! OptiX v2.0 Y2K Optical Archive Background:
//! - Widescreen dark halftone + digital orchid Rize Kamishiro artwork with smooth parallax
//! - Zero broken tofu glyphs (pure ASCII/Latin Y2K editorial telemetry + custom drawn micro-barcodes)
//! - Crisp vertical dashed archive rails, 6-point Y2K asterisks, animated phosphor scan beam
//! - Sleek Y2K Winamp-style LCD spectrum analyzer (active & standby) + CRT scanlines

use crate::ui::theme::{
    BG_VOID, CRIMSON_RIZE, GLASS_BORDER_DIM, MAGENTA_GLOW, OPTICAL_CYAN, PURPLE_ELECTRIC,
    PURPLE_LIGHT, TEXT_MUTED,
};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, TextureId, Vec2};

#[derive(Clone, Copy)]
pub struct BgCamera {
    pub yaw: f32,
    pub pitch: f32,
    #[allow(dead_code)]
    pub zoom: f32,
    pub parallax: Vec2,
    pub audio_active: bool,
    pub total_discs: usize,
}

fn draw_y2k_asterisk(painter: &Painter, center: Pos2, radius: f32, rot: f32, color: Color32) {
    for k in 0..3 {
        let a = rot + k as f32 * (std::f32::consts::PI / 3.0);
        let dx = a.cos() * radius;
        let dy = a.sin() * radius;
        painter.line_segment(
            [Pos2::new(center.x - dx, center.y - dy), Pos2::new(center.x + dx, center.y + dy)],
            Stroke::new(1.8_f32, color),
        );
    }
}

fn draw_vertical_dashed_guide(
    painter: &Painter,
    x: f32,
    top: f32,
    bottom: f32,
    phase: f32,
    color: Color32,
) {
    let dash = 7.0_f32;
    let gap = 13.0_f32;
    let step = dash + gap;
    let mut y = top + (phase % step) - step;
    while y < bottom {
        let y0 = y.max(top);
        let y1 = (y + dash).min(bottom);
        if y1 > y0 {
            painter.line_segment(
                [Pos2::new(x, y0), Pos2::new(x, y1)],
                Stroke::new(1.0_f32, color),
            );
        }
        y += step;
    }
}

/// Crisp Y2K micro-barcode accent (inspired by PS1/Xbox Japanese editorial covers).
fn draw_micro_barcode(painter: &Painter, origin: Pos2, height: f32, color: Color32) {
    let widths = [2.0_f32, 1.0, 3.0, 1.0, 1.5, 2.5, 1.0, 2.0, 1.0, 3.5, 1.0, 2.0, 1.5, 1.0, 2.5];
    let mut x = origin.x;
    for (i, w) in widths.iter().enumerate() {
        if i % 2 == 0 {
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(x, origin.y), Vec2::new(*w, height)),
                0.0_f32,
                color,
            );
        }
        x += *w + 1.5;
    }
}

/// Sleek Winamp-inspired Y2K LCD equalizer strip (pulses softly even in standby mode).
fn draw_y2k_lcd_equalizer(painter: &Painter, origin: Pos2, time: f32, active: bool) {
    let bars = 14usize;
    let bar_w = 3.5_f32;
    let gap = 2.0_f32;
    let max_h = 18.0_f32;
    let total_w = bars as f32 * (bar_w + gap) + 10.0;

    let box_rect = Rect::from_min_size(
        Pos2::new(origin.x - 5.0, origin.y - 4.0),
        Vec2::new(total_w, max_h + 8.0),
    );
    painter.rect_filled(
        box_rect,
        2.0_f32,
        Color32::from_rgba_unmultiplied(10, 3, 22, 185),
    );
    painter.rect_stroke(
        box_rect,
        2.0_f32,
        Stroke::new(1.0_f32, GLASS_BORDER_DIM),
        egui::StrokeKind::Inside,
    );

    for i in 0..bars {
        let fi = i as f32;
        let lvl = if active {
            let v = ((time * (2.5 + fi * 0.27) + fi * 1.1).sin() * 0.5 + 0.5)
                * ((time * (1.2 + fi * 0.14) + 0.6).cos() * 0.4 + 0.6);
            (0.22 + v * 0.78).clamp(0.18, 1.0)
        } else {
            // Subtle calm optical carrier wave in standby so it never looks dead/broken
            0.22 + 0.18 * ((time * 1.4 + fi * 0.55).sin() * 0.5 + 0.5)
        };
        let segs = (lvl * 5.0).round().max(1.0) as usize;
        let x = origin.x + fi * (bar_w + gap);
        for s in 0..segs {
            let y = origin.y + max_h - (s as f32 + 1.0) * 3.3;
            let col = if s >= 4 {
                Color32::from_rgba_unmultiplied(CRIMSON_RIZE.r(), 88, 165, 190)
            } else if s >= 2 {
                Color32::from_rgba_unmultiplied(MAGENTA_GLOW.r(), 146, 255, 175)
            } else {
                Color32::from_rgba_unmultiplied(PURPLE_ELECTRIC.r(), PURPLE_ELECTRIC.g(), 255, 150)
            };
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(bar_w, 2.0)),
                0.0_f32,
                col,
            );
        }
    }
}

pub fn draw_xbox_wireframe_bg(
    painter: &Painter,
    rect: Rect,
    bg_tex: Option<TextureId>,
    time: f64,
    speed: f32,
    crt_scanlines: bool,
    cam: BgCamera,
) {
    let t = time as f32 * speed.clamp(0.0, 2.5);

    // 1. Pitch-black obsidian archive base
    painter.rect_filled(rect, 0.0_f32, BG_VOID);

    let px = cam.parallax.x * 24.0 + cam.yaw * 16.0;
    let py = cam.parallax.y * 16.0 + cam.pitch * 18.0;

    // 2. Widescreen Y2K Rize Kamishiro + Digital Orchid backdrop with parallax
    if let Some(tex) = bg_tex {
        let scale = 1.07_f32;
        let img_rect = Rect::from_center_size(
            Pos2::new(rect.center().x - px * 0.60, rect.center().y - py * 0.50),
            Vec2::new(rect.width() * scale, rect.height() * scale),
        );
        painter.image(
            tex,
            img_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_rgba_unmultiplied(242, 228, 255, 226),
        );
        painter.rect_filled(
            rect,
            0.0_f32,
            Color32::from_rgba_unmultiplied(6, 2, 14, 68),
        );
    }

    // 3. Y2K vertical dashed editorial guide rails
    let guide_col = Color32::from_rgba_unmultiplied(214, 152, 255, 36);
    for (idx, frac) in [0.065_f32, 0.495, 0.935].iter().enumerate() {
        let x = rect.left() + rect.width() * frac - px * (0.10 + idx as f32 * 0.04);
        draw_vertical_dashed_guide(
            painter,
            x,
            rect.top() + 44.0,
            rect.bottom(),
            t * 8.0 * (idx as f32 + 1.0),
            guide_col,
        );
    }

    // 4. Razor-thin top Y2K Optical BIOS telemetry rail (zero clunky navbar!)
    let top_line_y = rect.top() + 44.0;
    painter.line_segment(
        [Pos2::new(rect.left() + 20.0, top_line_y), Pos2::new(rect.right() - 20.0, top_line_y)],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(166, 108, 238, 86)),
    );
    // Tiny crimson diode anchor on left end of top rail
    painter.circle_filled(Pos2::new(rect.left() + 26.0, rect.top() + 22.0), 3.2, CRIMSON_RIZE);
    painter.text(
        Pos2::new(rect.left() + 38.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        "OPTIX // SPECIMEN-07",
        FontId::monospace(11.5),
        PURPLE_LIGHT,
    );
    painter.text(
        Pos2::new(rect.left() + 38.0, rect.top() + 31.0),
        Align2::LEFT_CENTER,
        format!("OPTICAL DISC ARCHIVE  •  {:02} DISCS", cam.total_discs),
        FontId::monospace(9.5),
        TEXT_MUTED,
    );

    // Live Y2K LCD spectrum equalizer beside left header
    draw_y2k_lcd_equalizer(
        painter,
        Pos2::new(rect.left() + 262.0, rect.top() + 13.0),
        t,
        cam.audio_active,
    );

    // Right side of top BIOS rail: micro-barcode + system tag
    draw_micro_barcode(
        painter,
        Pos2::new(rect.right() - 210.0, rect.top() + 13.0),
        18.0,
        Color32::from_rgba_unmultiplied(214, 174, 255, 115),
    );
    painter.text(
        Pos2::new(rect.right() - 24.0, rect.top() + 16.0),
        Align2::RIGHT_CENTER,
        "RIZE.VER // 2001",
        FontId::monospace(10.5),
        Color32::from_rgba_unmultiplied(228, 186, 255, 145),
    );
    painter.text(
        Pos2::new(rect.right() - 24.0, rect.top() + 31.0),
        Align2::RIGHT_CENTER,
        "F11 FULLSCREEN",
        FontId::monospace(9.0),
        Color32::from_rgba_unmultiplied(OPTICAL_CYAN.r(), OPTICAL_CYAN.g(), OPTICAL_CYAN.b(), 125),
    );

    // 5. Slow horizontal phosphor laser scanline sweeping delicately across canvas
    let beam_y = top_line_y + ((t * 0.075).fract()) * (rect.height() - 44.0);
    painter.line_segment(
        [Pos2::new(rect.left(), beam_y), Pos2::new(rect.right(), beam_y)],
        Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(MAGENTA_GLOW.r(), 64, 245, 18)),
    );
    painter.line_segment(
        [Pos2::new(rect.left(), beam_y), Pos2::new(rect.right(), beam_y)],
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 224, 255, 42)),
    );

    // 6. Subtle floating 6-point Y2K asterisks (`*`)
    for (idx, &(fx, fy, rad, spin)) in [
        (0.065_f32, 0.28_f32, 7.5_f32, 0.22_f32),
        (0.935, 0.42, 9.0, -0.18),
        (0.065, 0.78, 7.0, 0.28),
    ]
    .iter()
    .enumerate()
    {
        let p = Pos2::new(
            rect.left() + rect.width() * fx - px * 0.14,
            rect.top() + rect.height() * fy + (t * 0.65 + idx as f32).sin() * 6.0 - py * 0.14,
        );
        let alpha = (110.0 + 70.0 * (t * 1.3 + idx as f32 * 1.7).sin().abs()) as u8;
        draw_y2k_asterisk(
            painter,
            p,
            rad,
            t * spin + idx as f32,
            Color32::from_rgba_unmultiplied(250, 226, 255, alpha),
        );
    }

    // 7. Live XYZ archive telemetry in bottom-right
    let tx = 42.8 + cam.parallax.x * 12.4 + cam.yaw * 10.0;
    let ty = 119.3 + cam.parallax.y * 8.6 + cam.pitch * 10.0;
    let tz = 7.0 + (t * 0.2).sin() * 0.4;
    painter.text(
        Pos2::new(rect.right() - 26.0, rect.bottom() - 84.0),
        Align2::RIGHT_CENTER,
        format!("X {:05.1} // Y {:05.1} // Z {:04.1}", tx, ty, tz),
        FontId::monospace(9.5),
        Color32::from_rgba_unmultiplied(226, 188, 255, 96),
    );

    // 8. Soft edge vignette
    let edge_h = rect.height() * 0.12;
    let edge_w = rect.width() * 0.08;
    for step in 0..4 {
        let f = 1.0 - step as f32 / 4.0;
        let a = (f * f * 105.0) as u8;
        let col = Color32::from_rgba_unmultiplied(4, 1, 8, a);
        let h = edge_h * (step as f32 + 1.0) / 4.0;
        let w = edge_w * (step as f32 + 1.0) / 4.0;
        painter.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + h)), 0.0_f32, col);
        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - h), rect.max), 0.0_f32, col);
        painter.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.left() + w, rect.bottom())), 0.0_f32, col);
        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.right() - w, rect.top()), rect.max), 0.0_f32, col);
    }

    // 9. Crisp horizontal CRT scanlines
    if crt_scanlines {
        let scan_col = Color32::from_rgba_unmultiplied(4, 1, 9, 44);
        let mut y = rect.top();
        while y < rect.bottom() {
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0_f32, scan_col),
            );
            y += 3.0;
        }
    }
}
