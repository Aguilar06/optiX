//! Y2K Retro Cyber-Archive × Rize Kamishiro animated GPU background:
//! Inspired directly by the user's Y2K references (NOVA ORCHID Specimen 07, CRT phosphor scanline
//! glitch, FFVIII PS1 halftone magazine aesthetic, and Waiora Y2K Winamp LCD equalizer):
//! - Widescreen dark Y2K dithered Rize + Digital Orchid artwork with smooth 3D parallax
//! - Vertical dashed archive guide rails & glowing 6-point Y2K asterisks (*)
//! - Animated white technical crop-reticle bounding boxes with square corner handles & live XYZ telemetry
//! - Subtle Winamp-style animated purple LCD spectrum bars + Japanese/English archive micro-print + CRT scanlines

use crate::ui::theme::{BG_VOID, CRIMSON_RIZE, MAGENTA_GLOW, PURPLE_CORE, PURPLE_ELECTRIC, PURPLE_LIGHT};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, TextureId, Vec2};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct BgCamera {
    pub yaw: f32,
    pub pitch: f32,
    #[allow(dead_code)]
    pub zoom: f32,
    pub parallax: Vec2,
    pub audio_active: bool,
}

/// Draws a crisp glowing 6-point Y2K asterisk (`*`) like NOVA ORCHID (no solid circle behind it!).
fn draw_y2k_asterisk(painter: &Painter, center: Pos2, radius: f32, rot: f32, color: Color32) {
    for k in 0..3 {
        let a = rot + k as f32 * (std::f32::consts::PI / 3.0);
        let dx = a.cos() * radius;
        let dy = a.sin() * radius;
        painter.line_segment(
            [Pos2::new(center.x - dx, center.y - dy), Pos2::new(center.x + dx, center.y + dy)],
            Stroke::new(2.0_f32, color),
        );
    }
    painter.circle_filled(center, 1.4, Color32::from_rgba_unmultiplied(255, 245, 255, color.a()));
}

/// Draws a crisp Y2K technical crop-reticle bounding box with tiny square handles (exact NOVA ORCHID detail!).
fn draw_crop_reticle(painter: &Painter, rect: Rect, alpha: u8) {
    let line_col = Color32::from_rgba_unmultiplied(245, 224, 255, alpha);
    let glow_col = Color32::from_rgba_unmultiplied(MAGENTA_GLOW.r(), 92, 245, alpha / 3);
    painter.rect_stroke(rect, 0.0_f32, Stroke::new(3.0_f32, glow_col), egui::StrokeKind::Middle);
    painter.rect_stroke(rect, 0.0_f32, Stroke::new(1.0_f32, line_col), egui::StrokeKind::Middle);

    // 8 tiny perimeter handle squares + 1 center anchor square
    let pts = [
        rect.left_top(),
        Pos2::new(rect.center().x, rect.top()),
        rect.right_top(),
        Pos2::new(rect.right(), rect.center().y),
        rect.right_bottom(),
        Pos2::new(rect.center().x, rect.bottom()),
        rect.left_bottom(),
        Pos2::new(rect.left(), rect.center().y),
        rect.center(),
    ];
    for p in pts {
        let sq = Rect::from_center_size(p, Vec2::splat(4.5));
        painter.rect_filled(sq, 0.0_f32, Color32::from_rgba_unmultiplied(12, 3, 22, alpha));
        painter.rect_stroke(sq, 0.0_f32, Stroke::new(1.0_f32, line_col), egui::StrokeKind::Inside);
    }
}

/// Draws a dashed vertical Y2K layout guide line.
fn draw_vertical_dashed_guide(painter: &Painter, x: f32, top: f32, bottom: f32, phase: f32, color: Color32) {
    let dash = 8.0_f32;
    let gap = 12.0_f32;
    let step = dash + gap;
    let mut y = top + (phase % step) - step;
    while y < bottom {
        let y0 = y.max(top);
        let y1 = (y + dash).min(bottom);
        if y1 > y0 {
            painter.line_segment([Pos2::new(x, y0), Pos2::new(x, y1)], Stroke::new(1.0_f32, color));
        }
        y += step;
    }
}

/// Draws a tiny classic Y2K Winamp-style animated purple LCD spectrum analyzer (homage to Waiora skin!).
fn draw_y2k_mini_equalizer(painter: &Painter, origin: Pos2, time: f32, active: bool) {
    let bars = 12usize;
    let bar_w = 4.0_f32;
    let gap = 2.5_f32;
    let max_h = 22.0_f32;
    let box_rect = Rect::from_min_size(
        Pos2::new(origin.x - 6.0, origin.y - 6.0),
        Vec2::new(bars as f32 * (bar_w + gap) + 10.0, max_h + 12.0),
    );
    painter.rect_filled(box_rect, 3.0_f32, Color32::from_rgba_unmultiplied(14, 4, 30, 155));
    painter.rect_stroke(
        box_rect,
        3.0_f32,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(168, 92, 255, 110)),
        egui::StrokeKind::Inside,
    );

    for i in 0..bars {
        let fi = i as f32;
        let lvl = if active {
            let v = ((time * (2.6 + fi * 0.31) + fi * 1.3).sin() * 0.5 + 0.5)
                * ((time * (1.3 + fi * 0.17) + 0.8).cos() * 0.4 + 0.6);
            (0.18 + v * 0.82).clamp(0.15, 1.0)
        } else {
            0.14
        };
        let segs = (lvl * 6.0).round() as usize;
        let x = origin.x + fi * (bar_w + gap);
        for s in 0..segs {
            let y = origin.y + max_h - (s as f32 + 1.0) * 3.4;
            let col = if s >= 4 {
                Color32::from_rgba_unmultiplied(MAGENTA_GLOW.r(), 145, 255, 170)
            } else {
                Color32::from_rgba_unmultiplied(PURPLE_ELECTRIC.r(), PURPLE_ELECTRIC.g(), 255, 145)
            };
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(bar_w, 2.2)),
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

    // 1. Pure deep Y2K archive pitch-black base (#040108)
    painter.rect_filled(rect, 0.0_f32, BG_VOID);

    // Smooth parallax offset (subtle so art drifts with depth when moving mouse or changing screen)
    let px = cam.parallax.x * 26.0 + cam.yaw * 18.0;
    let py = cam.parallax.y * 18.0 + cam.pitch * 22.0;

    // 2. Bespoke widescreen Y2K Rize Kamishiro + Pixel-Dithered Digital Orchid artwork
    if let Some(tex) = bg_tex {
        // Cover viewport cleanly with slight zoom margin for seamless parallax panning
        let scale = 1.08_f32;
        let w = rect.width() * scale;
        let h = rect.height() * scale;
        let img_rect = Rect::from_center_size(
            Pos2::new(rect.center().x - px * 0.65, rect.center().y - py * 0.55),
            Vec2::new(w, h),
        );
        painter.image(
            tex,
            img_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_rgba_unmultiplied(238, 224, 255, 218),
        );
        // Subtle dark atmospheric veil on left-center so UI text & spinning discs always pop crisply
        painter.rect_filled(
            rect,
            0.0_f32,
            Color32::from_rgba_unmultiplied(7, 2, 16, 82),
        );
    } else {
        // Fallback moody orchid glow if texture missing
        let c = Pos2::new(rect.right() - rect.width() * 0.25, rect.center().y);
        for i in (0..6).rev() {
            let k = (i + 1) as f32 / 6.0;
            painter.circle_filled(
                c,
                rect.width() * 0.45 * k,
                Color32::from_rgba_unmultiplied(112, 26, 198, ((1.0 - k) * 70.0) as u8),
            );
        }
    }

    // 3. Y2K "NOVA ORCHID" vertical dashed editorial guide rails
    let guide_col = Color32::from_rgba_unmultiplied(230, 146, 255, 42);
    let guide_xs = [0.08_f32, 0.50, 0.91];
    for (idx, frac) in guide_xs.iter().enumerate() {
        let x = rect.left() + rect.width() * frac - px * (0.12 + idx as f32 * 0.04);
        draw_vertical_dashed_guide(painter, x, rect.top(), rect.bottom(), t * 10.0 * (idx as f32 + 1.0), guide_col);
    }

    // Faint horizontal phosphor scan-beam hairline sweeping lazily across screen
    let beam_y = rect.top() + ((t * 0.085).fract()) * rect.height();
    painter.line_segment(
        [Pos2::new(rect.left(), beam_y), Pos2::new(rect.right(), beam_y)],
        Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(MAGENTA_GLOW.r(), 64, 245, 22)),
    );
    painter.line_segment(
        [Pos2::new(rect.left(), beam_y), Pos2::new(rect.right(), beam_y)],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 220, 255, 48)),
    );

    // 4. Glowing 6-point Y2K asterisks (`*`) positioned along the archive rails
    let ast_positions = [
        (0.08_f32, 0.24_f32, 9.5_f32, 0.25_f32),
        (0.91, 0.44, 11.0, -0.20),
        (0.14, 0.84, 8.5, 0.32),
    ];
    for (idx, &(fx, fy, rad, spin)) in ast_positions.iter().enumerate() {
        let p = Pos2::new(
            rect.left() + rect.width() * fx - px * 0.18,
            rect.top() + rect.height() * fy + (t * 0.7 + idx as f32).sin() * 8.0 - py * 0.18,
        );
        let pulse = (125.0 + 75.0 * (t * 1.4 + idx as f32 * 1.8).sin().abs()) as u8;
        draw_y2k_asterisk(
            painter,
            p,
            rad,
            t * spin + idx as f32,
            Color32::from_rgba_unmultiplied(255, 220, 255, pulse),
        );
    }

    // 5. Subtle live XYZ archive coordinates in lower-right (keeps Rize's face & built-in reticles crisp!)
    let tx = 42.8 + cam.parallax.x * 12.4 + cam.yaw * 10.0;
    let ty = 119.3 + cam.parallax.y * 8.6 + cam.pitch * 10.0;
    let tz = 7.0 + (t * 0.2).sin() * 0.4;
    painter.text(
        Pos2::new(rect.right() - 28.0, rect.bottom() - 86.0),
        Align2::RIGHT_CENTER,
        format!("X: {:05.1}\nY: {:05.1}\nZ: {:04.1}", tx, ty, tz),
        FontId::monospace(10.0),
        Color32::from_rgba_unmultiplied(238, 198, 255, 118),
    );
    let _ = draw_crop_reticle;

    // 6. Editorial Y2K Archive corner micro-stamps + tiny Winamp LCD equalizer
    painter.text(
        Pos2::new(rect.left() + 26.0, rect.top() + 22.0),
        Align2::LEFT_CENTER,
        "SPECIMEN 07 // DIGITAL DISC ARCHIVE",
        FontId::monospace(10.5),
        Color32::from_rgba_unmultiplied(236, 196, 255, 128),
    );
    painter.text(
        Pos2::new(rect.left() + 26.0, rect.top() + 38.0),
        Align2::LEFT_CENTER,
        "神代 リゼ  •  OPTIX OS 2001",
        FontId::monospace(10.0),
        Color32::from_rgba_unmultiplied(196, 134, 255, 96),
    );
    draw_y2k_mini_equalizer(
        painter,
        Pos2::new(rect.left() + 32.0, rect.top() + 56.0),
        t,
        cam.audio_active,
    );

    painter.text(
        Pos2::new(rect.right() - 24.0, rect.top() + 22.0),
        Align2::RIGHT_CENTER,
        "ARCHIVE // RIZE.VER",
        FontId::monospace(10.5),
        Color32::from_rgba_unmultiplied(226, 168, 255, 110),
    );

    // Subtle tiny floating Y2K phosphor pixel sparks
    for i in 0..18 {
        let fi = i as f32;
        let x = rect.left() + ((fi * 0.618 + t * 0.012).fract()) * rect.width();
        let y = rect.top() + (1.0 - ((fi * 0.371 + t * 0.022).fract())) * rect.height();
        let pulse = (45.0 + 75.0 * (t * 2.1 + fi * 1.9).sin().abs()) as u8;
        let col = if i % 4 == 0 {
            Color32::from_rgba_unmultiplied(CRIMSON_RIZE.r(), 92, 185, pulse)
        } else if i % 2 == 0 {
            Color32::from_rgba_unmultiplied(PURPLE_LIGHT.r(), PURPLE_LIGHT.g(), 255, pulse)
        } else {
            Color32::from_rgba_unmultiplied(PURPLE_CORE.r(), PURPLE_CORE.g(), 255, pulse)
        };
        painter.rect_filled(Rect::from_center_size(Pos2::new(x, y), Vec2::splat(2.4)), 0.0_f32, col);
    }

    // 7. Edge vignette so the center glows cleanly
    let edge_h = rect.height() * 0.14;
    let edge_w = rect.width() * 0.10;
    for step in 0..4 {
        let f = 1.0 - step as f32 / 4.0;
        let a = (f * f * 120.0) as u8;
        let col = Color32::from_rgba_unmultiplied(4, 1, 9, a);
        let h = edge_h * (step as f32 + 1.0) / 4.0;
        let w = edge_w * (step as f32 + 1.0) / 4.0;
        painter.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + h)), 0.0_f32, col);
        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - h), rect.max), 0.0_f32, col);
        painter.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.left() + w, rect.bottom())), 0.0_f32, col);
        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.right() - w, rect.top()), rect.max), 0.0_f32, col);
    }

    // 8. Authentic CRT horizontal phosphor scanlines
    if crt_scanlines {
        let scan_col = Color32::from_rgba_unmultiplied(5, 1, 10, 48);
        let mut y = rect.top();
        while y < rect.bottom() {
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0_f32, scan_col),
            );
            y += 3.0;
        }
    }

    let _ = (t * 0.01) % TAU;
}
