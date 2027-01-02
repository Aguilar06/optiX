//! OptiX v2.0 Home Screen:
//! - Left: Seamless cyber-ASCII glitch Rize Kamishiro portrait (zero circle/boxes over her!)
//! - Center: Precision Y2K Orbital Spindle Spine with 4 optical lens nodes & numbered laser-indexed Xbox blades!

use crate::ui::theme::{
    CRIMSON_RIZE, GLASS_BORDER, GLASS_BORDER_DIM, GLASS_PANEL, OPTICAL_CYAN, PURPLE_ELECTRIC,
    SELECT_BAR_FILL, SELECT_BAR_GLOSS, SELECT_BAR_RIM, SELECT_TEXT, TEXT_BRIGHT, TEXT_MUTED,
    WIRE_TENDRIL,
};
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, TextureId, Ui,
    Vec2,
};
use std::f32::consts::TAU;

fn draw_y2k_star(painter: &Painter, center: Pos2, radius: f32, rot: f32, alpha: u8) {
    let col = Color32::from_rgba_unmultiplied(255, 228, 255, alpha);
    for k in 0..3 {
        let a = rot + k as f32 * (std::f32::consts::PI / 3.0);
        let dx = a.cos() * radius;
        let dy = a.sin() * radius;
        painter.line_segment(
            [Pos2::new(center.x - dx, center.y - dy), Pos2::new(center.x + dx, center.y + dy)],
            Stroke::new(1.6_f32, col),
        );
    }
}

/// Seamless left-side Rize Kamishiro cyber-ASCII portrait directly on the Y2K canvas (no circle/boxes!).
pub fn draw_rize_xbox_orb(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    rize_tex: Option<TextureId>,
    time: f64,
    glitch_intensity: f32,
) {
    let t = time as f32;
    let portrait_size = radius * 3.15;
    let img_rect = Rect::from_center_size(center, Vec2::splat(portrait_size));

    if let Some(tex) = rize_tex {
        let uv_rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(
            tex,
            img_rect,
            uv_rect,
            Color32::from_rgba_unmultiplied(255, 245, 255, 248),
        );

        if glitch_intensity > 0.02 {
            let beat = ((t * 2.1).sin() * (t * 6.4).cos()).abs();
            if beat > 0.86 {
                let shift = (beat - 0.86) * 26.0 * glitch_intensity;
                let band_y = ((t * 1.5).sin() * 0.28 + 0.48).clamp(0.22, 0.76);
                let bh = 0.045;
                let slice_uv = Rect::from_min_max(
                    Pos2::new(0.0, band_y - bh * 0.5),
                    Pos2::new(1.0, band_y + bh * 0.5),
                );
                let y0 = img_rect.top() + (band_y - bh * 0.5) * img_rect.height();
                let y1 = img_rect.top() + (band_y + bh * 0.5) * img_rect.height();
                let slice_rect = Rect::from_min_max(
                    Pos2::new(img_rect.left() + shift, y0),
                    Pos2::new(img_rect.right() + shift, y1),
                );
                painter.image(
                    tex,
                    slice_rect,
                    slice_uv,
                    Color32::from_rgba_unmultiplied(
                        CRIMSON_RIZE.r(),
                        CRIMSON_RIZE.g(),
                        220,
                        (86.0 * glitch_intensity) as u8,
                    ),
                );
            }
        }
    }

    // Minimal Y2K asterisks & registration marks cleanly outside her face
    draw_y2k_star(
        painter,
        Pos2::new(center.x - radius * 0.96, center.y + radius * 0.14),
        7.5,
        t * 0.22,
        145,
    );
    draw_y2k_star(
        painter,
        Pos2::new(center.x + radius * 0.66, center.y - radius * 0.84),
        6.5,
        -t * 0.20,
        125,
    );

    let cross_col = Color32::from_rgba_unmultiplied(238, 212, 255, 78);
    for pos in [
        Pos2::new(center.x - radius * 0.94, center.y - radius * 1.02),
        Pos2::new(center.x - radius * 0.94, center.y + radius * 1.02),
    ] {
        painter.line_segment(
            [Pos2::new(pos.x - 12.0, pos.y), Pos2::new(pos.x + 12.0, pos.y)],
            Stroke::new(1.0_f32, cross_col),
        );
        painter.line_segment(
            [Pos2::new(pos.x, pos.y - 12.0), Pos2::new(pos.x, pos.y + 12.0)],
            Stroke::new(1.0_f32, cross_col),
        );
    }
}

/// Precision Y2K curved 4-node Xbox optical menu with numbered blades & live micro-telemetry!
pub fn draw_xbox_home_blades(
    ui: &mut Ui,
    orb_center: Pos2,
    orb_radius: f32,
    items: &[(&str, &str); 4], // (LABEL, RIGHT_TELEMETRY)
    selected_idx: usize,
    time: f64,
) -> (Option<usize>, Option<usize>) {
    let painter = ui.painter().clone();
    let t = time as f32;
    let mut clicked = None;
    let mut hovered_idx = None;

    let angles: [f32; 4] = [-0.62, -0.20, 0.22, 0.64];
    let arc_rx = orb_radius * 1.32;
    let arc_ry = orb_radius * 1.46;

    let mut nodes = [Pos2::ZERO; 4];
    for (i, &ang) in angles.iter().enumerate() {
        nodes[i] = Pos2::new(
            orb_center.x + ang.cos() * arc_rx,
            orb_center.y + ang.sin() * arc_ry,
        );
    }

    // Smooth curved optical spine connecting the 4 spindle nodes
    let mut spine = Vec::with_capacity(32);
    for s in 0..=30 {
        let a = -0.76 + (s as f32 / 30.0) * 1.54;
        spine.push(Pos2::new(
            orb_center.x + a.cos() * arc_rx,
            orb_center.y + a.sin() * arc_ry,
        ));
    }
    painter.add(Shape::line(spine, Stroke::new(1.2_f32, WIRE_TENDRIL)));

    // Subtle secondary parallel arc with degree ticks
    let mut sub_spine = Vec::with_capacity(24);
    for s in 0..=22 {
        let a = -0.68 + (s as f32 / 22.0) * 1.38;
        sub_spine.push(Pos2::new(
            orb_center.x + a.cos() * (arc_rx + 14.0),
            orb_center.y + a.sin() * (arc_ry + 8.0),
        ));
    }
    painter.add(Shape::line(
        sub_spine,
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(150, 96, 224, 65)),
    ));

    let blade_w = (ui.available_width() * 0.29).clamp(250.0, 355.0);
    let blade_h = 38.0;

    for (i, &(label, meta)) in items.iter().enumerate() {
        let node = nodes[i];
        let bar_left = node.x + 36.0;
        let bar_rect = Rect::from_min_size(
            Pos2::new(bar_left, node.y - blade_h * 0.5),
            Vec2::new(blade_w, blade_h),
        );
        let hit_rect = Rect::from_min_max(
            Pos2::new(node.x - 24.0, bar_rect.top() - 8.0),
            Pos2::new(bar_rect.right() + 14.0, bar_rect.bottom() + 8.0),
        );

        let resp: Response =
            ui.interact(hit_rect, ui.id().with(("home_optix_blade", i)), Sense::click());
        if resp.hovered() {
            hovered_idx = Some(i);
        }
        if resp.clicked() {
            clicked = Some(i);
        }

        let active = i == selected_idx || resp.hovered();
        let pulse = 0.5 + 0.5 * (t * 4.2 + i as f32).sin();

        // Thin optical bridge connecting spindle node to blade
        painter.line_segment(
            [Pos2::new(node.x + 18.0, node.y), Pos2::new(bar_left + 4.0, node.y)],
            Stroke::new(
                if active { 1.8_f32 } else { 1.0_f32 },
                if active { Color32::WHITE } else { WIRE_TENDRIL },
            ),
        );

        // Tapered Y2K hardware blade
        let r = if active {
            bar_rect.translate(Vec2::new(8.0, 0.0))
        } else {
            bar_rect
        };
        let cut = 10.0;
        let poly = vec![
            Pos2::new(r.left() + 4.0, r.top()),
            Pos2::new(r.right() - cut, r.top()),
            Pos2::new(r.right(), r.top() + cut),
            Pos2::new(r.right(), r.bottom() - 4.0),
            Pos2::new(r.right() - 4.0, r.bottom()),
            Pos2::new(r.left() + 4.0, r.bottom()),
            Pos2::new(r.left(), r.bottom() - 4.0),
            Pos2::new(r.left(), r.top() + 4.0),
        ];

        if active {
            painter.add(Shape::convex_polygon(
                poly,
                SELECT_BAR_FILL,
                Stroke::new(1.5_f32, SELECT_BAR_RIM),
            ));
            let gloss = Rect::from_min_max(
                Pos2::new(r.left() + 6.0, r.top() + 1.5),
                Pos2::new(r.right() - cut, r.top() + r.height() * 0.42),
            );
            painter.rect_filled(gloss, 1.0_f32, SELECT_BAR_GLOSS);
            // Crimson laser left edge bar
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(r.left(), r.top() + 4.0), Vec2::new(4.0, r.height() - 8.0)),
                0.0_f32,
                CRIMSON_RIZE,
            );
        } else {
            painter.add(Shape::convex_polygon(
                poly,
                GLASS_PANEL,
                Stroke::new(1.0_f32, GLASS_BORDER_DIM),
            ));
        }

        // Precision calibrated optical spindle node (smoked lens + rotating tick ring + crimson diode!)
        let nr = if active { 20.0 } else { 16.5 };
        painter.circle_filled(node, nr, Color32::from_rgba_unmultiplied(10, 3, 22, 236));
        painter.circle_stroke(
            node,
            nr,
            Stroke::new(
                if active { 1.8_f32 } else { 1.2_f32 },
                if active { Color32::WHITE } else { GLASS_BORDER },
            ),
        );
        if active {
            // Rotating outer optical micrometer ring on focused node!
            let outer_r = nr + 5.5;
            for tick in 0..12 {
                let a = t * 0.8 + (tick as f32 / 12.0) * TAU;
                painter.line_segment(
                    [
                        Pos2::new(node.x + a.cos() * (outer_r - 2.0), node.y + a.sin() * (outer_r - 2.0)),
                        Pos2::new(node.x + a.cos() * (outer_r + 2.0), node.y + a.sin() * (outer_r + 2.0)),
                    ],
                    Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(242, 222, 255, (140.0 + pulse * 90.0) as u8)),
                );
            }
            painter.circle_stroke(node, nr * 0.54, Stroke::new(1.2_f32, PURPLE_ELECTRIC));
            painter.circle_filled(node, 4.2, CRIMSON_RIZE);
        } else {
            painter.circle_stroke(node, nr * 0.48, Stroke::new(1.0_f32, GLASS_BORDER_DIM));
            painter.circle_filled(node, 2.2, PURPLE_ELECTRIC);
        }

        // Numbered index prefix + crisp label + right micro-telemetry!
        let idx_str = format!("0{}", i + 1);
        painter.text(
            Pos2::new(r.left() + 14.0, r.center().y),
            Align2::LEFT_CENTER,
            idx_str,
            FontId::monospace(11.5),
            if active { CRIMSON_RIZE } else { TEXT_MUTED },
        );
        painter.text(
            Pos2::new(r.left() + 38.0, r.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::monospace(15.5),
            if active { SELECT_TEXT } else { TEXT_BRIGHT },
        );
        painter.text(
            Pos2::new(r.right() - 16.0, r.center().y),
            Align2::RIGHT_CENTER,
            meta,
            FontId::monospace(10.0),
            if active {
                Color32::from_rgb(70, 22, 118)
            } else {
                OPTICAL_CYAN
            },
        );
    }

    (clicked, hovered_idx)
}
