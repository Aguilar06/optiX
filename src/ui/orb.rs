//! Seamless Y2K Left-Side Rize Kamishiro Cyber-ASCII Portrait (no covering glass orb/disc!)
//! paired with the iconic 4 curved Xbox glass orb-nodes + sleek tapered blades.

use crate::ui::theme::{
    CRIMSON_RIZE, GLASS_BORDER_DIM, MAGENTA_GLOW, PURPLE_CORE, PURPLE_ELECTRIC,
    SELECT_BAR_FILL, SELECT_BAR_GLOSS, SELECT_BAR_RIM, SELECT_TEXT, TEXT_BRIGHT, WIRE_TENDRIL,
};
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, TextureId, Ui,
    Vec2,
};

fn draw_y2k_star(painter: &Painter, center: Pos2, radius: f32, rot: f32, alpha: u8) {
    let col = Color32::from_rgba_unmultiplied(255, 226, 255, alpha);
    for k in 0..3 {
        let a = rot + k as f32 * (std::f32::consts::PI / 3.0);
        let dx = a.cos() * radius;
        let dy = a.sin() * radius;
        painter.line_segment(
            [Pos2::new(center.x - dx, center.y - dy), Pos2::new(center.x + dx, center.y + dy)],
            Stroke::new(1.8_f32, col),
        );
    }
}

/// Renders the left-side Rize Kamishiro cyber-ASCII glitch portrait blended seamlessly into
/// the Y2K background (NO circular orb or disc covering her!), complementing the right-side Y2K Rize wallpaper.
pub fn draw_rize_xbox_orb(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    rize_tex: Option<TextureId>,
    time: f64,
    glitch_intensity: f32,
) {
    let t = time as f32;
    let c = center;

    // Seamless Rize Kamishiro cyber-ASCII portrait directly on the pure dark Y2K canvas —
    // ZERO purple circles behind or over her, anchored cleanly like the right-side wallpaper!
    let portrait_size = radius * 3.15;
    let img_rect = Rect::from_center_size(c, Vec2::splat(portrait_size));

    if let Some(tex) = rize_tex {
        let uv_rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(
            tex,
            img_rect,
            uv_rect,
            Color32::from_rgba_unmultiplied(255, 245, 255, 248),
        );

        // Subtle animated CRT glitch strip matching the cyber-ASCII style
        if glitch_intensity > 0.02 {
            let beat = ((t * 2.1).sin() * (t * 6.4).cos()).abs();
            if beat > 0.86 {
                let shift = (beat - 0.86) * 28.0 * glitch_intensity;
                let band_y = ((t * 1.5).sin() * 0.28 + 0.48).clamp(0.22, 0.76);
                let bh = 0.048;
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
                        (88.0 * glitch_intensity) as u8,
                    ),
                );
            }
        }
    }

    // Crisp Y2K 6-point asterisks & technical registration crosshairs cleanly outside her face
    draw_y2k_star(
        painter,
        Pos2::new(c.x - radius * 0.96, c.y + radius * 0.14),
        8.0,
        t * 0.22,
        155,
    );
    draw_y2k_star(
        painter,
        Pos2::new(c.x + radius * 0.68, c.y - radius * 0.82),
        6.5,
        -t * 0.20,
        130,
    );

    let cross_col = Color32::from_rgba_unmultiplied(238, 212, 255, 86);
    for pos in [
        Pos2::new(c.x - radius * 0.94, c.y - radius * 1.02),
        Pos2::new(c.x - radius * 0.94, c.y + radius * 1.02),
    ] {
        painter.line_segment(
            [Pos2::new(pos.x - 14.0, pos.y), Pos2::new(pos.x + 14.0, pos.y)],
            Stroke::new(1.0_f32, cross_col),
        );
        painter.line_segment(
            [Pos2::new(pos.x, pos.y - 14.0), Pos2::new(pos.x, pos.y + 14.0)],
            Stroke::new(1.0_f32, cross_col),
        );
    }
}

/// Renders the exact 4 curved dark-glass orb-nodes + delicate organic wire mesh + sleek single-line Xbox blades!
pub fn draw_xbox_home_blades(
    ui: &mut Ui,
    orb_center: Pos2,
    orb_radius: f32,
    labels: &[&str; 4],
    selected_idx: usize,
    time: f64,
) -> (Option<usize>, Option<usize>) {
    let painter = ui.painter().clone();
    let t = time as f32;
    let mut clicked = None;
    let mut hovered_idx = None;

    // Sweeping C-curve right next to the left-side Rize portrait
    let angles: [f32; 4] = [-0.66, -0.22, 0.22, 0.66];
    let arc_rx = orb_radius * 1.28;
    let arc_ry = orb_radius * 1.48;

    let mut nodes = [Pos2::ZERO; 4];
    for (i, &ang) in angles.iter().enumerate() {
        nodes[i] = Pos2::new(
            orb_center.x + ang.cos() * arc_rx,
            orb_center.y + ang.sin() * arc_ry,
        );
    }

    // 1. Delicate organic wire tendrils connecting the 4 orb-nodes
    for w in nodes.windows(2) {
        let a = w[0];
        let b = w[1];
        let mid = Pos2::new((a.x + b.x) * 0.5 + 14.0, (a.y + b.y) * 0.5);
        painter.add(Shape::line(vec![a, mid, b], Stroke::new(1.5_f32, WIRE_TENDRIL)));
        let mid2 = Pos2::new((a.x + b.x) * 0.5 + 24.0, (a.y + b.y) * 0.5 + 5.0);
        painter.add(Shape::line(
            vec![
                Pos2::new(a.x + 12.0, a.y + 8.0),
                mid2,
                Pos2::new(b.x + 12.0, b.y - 8.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(156, 86, 236, 95)),
        ));
    }

    let blade_w = (ui.available_width() * 0.28).clamp(230.0, 340.0);
    let blade_h = 34.0;

    for (i, &label) in labels.iter().enumerate() {
        let node = nodes[i];
        let bar_left = node.x + 34.0;
        let bar_rect = Rect::from_min_size(
            Pos2::new(bar_left, node.y - blade_h * 0.5),
            Vec2::new(blade_w, blade_h),
        );
        let hit_rect = Rect::from_min_max(
            Pos2::new(node.x - 28.0, bar_rect.top() - 8.0),
            Pos2::new(bar_rect.right() + 14.0, bar_rect.bottom() + 8.0),
        );

        let resp: Response =
            ui.interact(hit_rect, ui.id().with(("home_xbox_blade", i)), Sense::click());
        if resp.hovered() {
            hovered_idx = Some(i);
        }
        if resp.clicked() {
            clicked = Some(i);
        }

        let active = i == selected_idx || resp.hovered();
        let pulse = 0.5 + 0.5 * (t * 4.0 + i as f32).sin();

        painter.line_segment(
            [Pos2::new(node.x + 20.0, node.y - 6.0), Pos2::new(bar_left + 4.0, node.y - 6.0)],
            Stroke::new(1.2_f32, WIRE_TENDRIL),
        );
        painter.line_segment(
            [Pos2::new(node.x + 18.0, node.y + 8.0), Pos2::new(bar_left + 12.0, node.y + 14.0)],
            Stroke::new(1.0_f32, GLASS_BORDER_DIM),
        );

        let r = if active {
            bar_rect.translate(Vec2::new(6.0, 0.0))
        } else {
            bar_rect
        };
        let cut = 8.0;
        let poly = vec![
            Pos2::new(r.left() + 6.0, r.top()),
            Pos2::new(r.right() - cut, r.top()),
            Pos2::new(r.right(), r.top() + cut),
            Pos2::new(r.right(), r.bottom() - 4.0),
            Pos2::new(r.right() - 4.0, r.bottom()),
            Pos2::new(r.left() + 6.0, r.bottom()),
            Pos2::new(r.left(), r.bottom() - 6.0),
            Pos2::new(r.left(), r.top() + 6.0),
        ];

        if active {
            painter.rect_filled(
                r.expand(5.0),
                8.0_f32,
                Color32::from_rgba_unmultiplied(198, 108, 255, (64.0 + pulse * 38.0) as u8),
            );
            painter.add(Shape::convex_polygon(
                poly,
                SELECT_BAR_FILL,
                Stroke::new(1.8_f32, SELECT_BAR_RIM),
            ));
            let gloss = Rect::from_min_max(
                Pos2::new(r.left() + 6.0, r.top() + 1.5),
                Pos2::new(r.right() - cut, r.top() + r.height() * 0.45),
            );
            painter.rect_filled(gloss, 3.0_f32, SELECT_BAR_GLOSS);
        } else {
            painter.add(Shape::convex_polygon(
                poly,
                Color32::from_rgba_unmultiplied(28, 9, 58, 165),
                Stroke::new(1.2_f32, GLASS_BORDER_DIM),
            ));
            painter.line_segment(
                [
                    Pos2::new(r.left() + 14.0, r.bottom() + 4.0),
                    Pos2::new(r.right() - 34.0, r.bottom() + 4.0),
                ],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(146, 76, 232, 72)),
            );
        }

        // Translucent dark-glass concentric orb-node
        let nr = if active { 23.0 } else { 20.5 };
        if active {
            painter.circle_filled(
                node,
                nr + 8.0,
                Color32::from_rgba_unmultiplied(212, 128, 255, (72.0 + pulse * 44.0) as u8),
            );
        }
        painter.circle_filled(node, nr, Color32::from_rgba_unmultiplied(14, 4, 30, 224));
        painter.circle_filled(
            node,
            nr * 0.72,
            if active {
                Color32::from_rgba_unmultiplied(226, 174, 255, 195)
            } else {
                Color32::from_rgba_unmultiplied(54, 18, 108, 145)
            },
        );
        painter.circle_filled(
            Pos2::new(node.x + 2.0, node.y + 2.0),
            nr * 0.44,
            if active {
                Color32::from_rgba_unmultiplied(148, 64, 238, 165)
            } else {
                Color32::from_rgba_unmultiplied(12, 3, 24, 215)
            },
        );
        let mut ng = Vec::with_capacity(10);
        for s in 0..=8 {
            let a = -2.5 + (s as f32 / 8.0) * 1.4;
            ng.push(Pos2::new(node.x + a.cos() * nr * 0.78, node.y + a.sin() * nr * 0.78));
        }
        painter.add(Shape::line(
            ng,
            Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(250, 238, 255, 120)),
        ));
        painter.circle_stroke(
            node,
            nr,
            Stroke::new(
                if active { 2.2_f32 } else { 1.6_f32 },
                if active { Color32::WHITE } else { PURPLE_ELECTRIC },
            ),
        );
        if active {
            painter.circle_filled(node, 4.0, MAGENTA_GLOW);
        } else {
            painter.circle_stroke(
                node,
                nr * 0.42,
                Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(PURPLE_CORE.r(), PURPLE_CORE.g(), PURPLE_CORE.b(), 125),
                ),
            );
        }

        painter.text(
            Pos2::new(r.left() + 18.0, r.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::monospace(17.0),
            if active { SELECT_TEXT } else { TEXT_BRIGHT },
        );
    }

    (clicked, hovered_idx)
}
