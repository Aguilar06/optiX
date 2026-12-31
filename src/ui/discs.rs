//! Optical CD/DVD Gdisk compositor & GPU-rotated spinning disc renderer.
//! Blends each game's cover art directly onto the glossy iridescent disc base (user's image #1).

use crate::models::Game;
use crate::ui::theme::{source_badge_color, CRIMSON_RIZE, PURPLE_CORE, PURPLE_LIGHT};
use egui::{
    epaint::{Mesh, Vertex},
    Color32, ColorImage, Context, Painter, Pos2, Rect, Stroke, TextureHandle, TextureId,
    TextureOptions,
};
use image::{imageops::FilterType, Rgba, RgbaImage};
use std::collections::HashMap;
use std::path::Path;

const DISC_TEX_SIZE: u32 = 384;

pub struct DiscTextureCache {
    disc_base: RgbaImage,
    discs: HashMap<String, (String, TextureHandle)>, // game_id -> (cover_path, texture)
    covers: HashMap<String, (String, TextureHandle)>, // game_id -> (cover_path, flat cover)
}

impl DiscTextureCache {
    pub fn new(disc_base_png: &[u8]) -> Self {
        let base = image::load_from_memory(disc_base_png)
            .map(|img| img.resize_exact(DISC_TEX_SIZE, DISC_TEX_SIZE, FilterType::Lanczos3).to_rgba8())
            .unwrap_or_else(|_| RgbaImage::new(DISC_TEX_SIZE, DISC_TEX_SIZE));
        Self {
            disc_base: base,
            discs: HashMap::new(),
            covers: HashMap::new(),
        }
    }

    pub fn invalidate(&mut self, game_id: &str) {
        self.discs.remove(game_id);
        self.covers.remove(game_id);
    }

    pub fn get_disc_texture(&mut self, ctx: &Context, game: &Game) -> TextureId {
        if let Some((cached_path, handle)) = self.discs.get(&game.id) {
            if cached_path == &game.cover_path {
                return handle.id();
            }
        }

        let rgba = self.compose_disc_image(game);
        let color_img = ColorImage::from_rgba_unmultiplied(
            [DISC_TEX_SIZE as usize, DISC_TEX_SIZE as usize],
            rgba.as_raw(),
        );
        let handle = ctx.load_texture(
            format!("gdisk_disc_{}", game.id),
            color_img,
            TextureOptions::LINEAR,
        );
        let id = handle.id();
        self.discs.insert(game.id.clone(), (game.cover_path.clone(), handle));
        id
    }

    #[allow(dead_code)]
    pub fn get_cover_texture(&mut self, ctx: &Context, game: &Game) -> Option<TextureId> {
        if game.cover_path.is_empty() {
            return None;
        }
        if let Some((cached_path, handle)) = self.covers.get(&game.id) {
            if cached_path == &game.cover_path {
                return Some(handle.id());
            }
        }
        let path = Path::new(&game.cover_path);
        if !path.is_file() {
            return None;
        }
        let img = image::open(path).ok()?;
        let resized = img.thumbnail(320, 480).to_rgba8();
        let (w, h) = resized.dimensions();
        let color_img = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], resized.as_raw());
        let handle = ctx.load_texture(
            format!("gdisk_cover_{}", game.id),
            color_img,
            TextureOptions::LINEAR,
        );
        let id = handle.id();
        self.covers.insert(game.id.clone(), (game.cover_path.clone(), handle));
        Some(id)
    }

    /// Composite circular-masked game cover art with iridescent optical disc sheen,
    /// translucent inner clamping ring, and hollow center spindle hole.
    fn compose_disc_image(&self, game: &Game) -> RgbaImage {
        let size = DISC_TEX_SIZE;
        let cover_opt = if !game.cover_path.is_empty() && Path::new(&game.cover_path).is_file() {
            image::open(&game.cover_path)
                .ok()
                .map(|img| img.resize_to_fill(size, size, FilterType::Triangle).to_rgba8())
        } else {
            None
        };

        let accent = source_badge_color(&game.source);
        let mut out = RgbaImage::new(size, size);
        let cx = size as f32 * 0.5;
        let cy = size as f32 * 0.5;
        let outer_r = size as f32 * 0.488;
        let rim_r = size as f32 * 0.458;
        let clamp_outer = size as f32 * 0.195;
        let clamp_inner = size as f32 * 0.115;
        let hole_r = size as f32 * 0.092;

        // Deterministic subtle tint shift for coverless procedural discs
        let hash_val = game
            .name
            .bytes()
            .fold(17u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
        let hue_bias = (hash_val % 60) as f32 / 60.0;

        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let dist = (dx * dx + dy * dy).sqrt();

                if dist > outer_r + 1.2 || dist < hole_r - 1.2 {
                    out.put_pixel(x, y, Rgba([0, 0, 0, 0]));
                    continue;
                }

                // Antialiased outer and inner hole alpha
                let mut alpha = 1.0f32;
                if dist > outer_r - 1.2 {
                    alpha *= ((outer_r + 1.2 - dist) / 2.4).clamp(0.0, 1.0);
                }
                if dist < hole_r + 1.2 {
                    alpha *= ((dist - (hole_r - 1.2)) / 2.4).clamp(0.0, 1.0);
                }

                let base_px = self.disc_base.get_pixel(x, y).0;
                let br = base_px[0] as f32;
                let bg = base_px[1] as f32;
                let bb = base_px[2] as f32;

                // Inner polycarbonate clamping ring around center hole
                if dist < clamp_outer {
                    let ring_alpha = if dist < clamp_inner { 0.85 } else { 0.62 };
                    let r = (br * 0.72 + 45.0).min(255.0) as u8;
                    let g = (bg * 0.68 + 30.0).min(255.0) as u8;
                    let b = (bb * 0.90 + 62.0).min(255.0) as u8;
                    out.put_pixel(x, y, Rgba([r, g, b, (alpha * ring_alpha * 255.0) as u8]));
                    continue;
                }

                // Outer metallic edge rim
                if dist > rim_r {
                    let r = (br * 0.85 + accent.r() as f32 * 0.28).min(255.0) as u8;
                    let g = (bg * 0.85 + accent.g() as f32 * 0.22).min(255.0) as u8;
                    let b = (bb * 0.92 + accent.b() as f32 * 0.30).min(255.0) as u8;
                    out.put_pixel(x, y, Rgba([r, g, b, (alpha * 255.0) as u8]));
                    continue;
                }

                if let Some(cov) = &cover_opt {
                    let c = cov.get_pixel(x, y).0;
                    // Blend game art (74%) with iridescent specular sheen from user's optical disc (26%)
                    let spec = ((br + bg + bb) / (3.0 * 255.0)).powf(1.45);
                    let r = (c[0] as f32 * 0.78 + br * (0.24 + spec * 0.28)).min(255.0) as u8;
                    let g = (c[1] as f32 * 0.78 + bg * (0.20 + spec * 0.24)).min(255.0) as u8;
                    let b = (c[2] as f32 * 0.82 + bb * (0.26 + spec * 0.30)).min(255.0) as u8;
                    out.put_pixel(x, y, Rgba([r, g, b, (alpha * 255.0) as u8]));
                } else {
                    // Coverless game: rich iridescent optical Gdisk (directly honoring image #1!)
                    let track_ring = if ((dist * 0.55) as i32) % 6 == 0 {
                        1.08
                    } else {
                        0.96
                    };
                    let r = ((br * (0.82 + hue_bias * 0.25) + accent.r() as f32 * 0.24) * track_ring)
                        .min(255.0) as u8;
                    let g = ((bg * 0.78 + accent.g() as f32 * 0.18) * track_ring).min(255.0) as u8;
                    let b = ((bb * 0.96 + accent.b() as f32 * 0.24) * track_ring).min(255.0) as u8;
                    out.put_pixel(x, y, Rgba([r, g, b, (alpha * 255.0) as u8]));
                }
            }
        }
        out
    }
}

/// Draw a GPU-rotated spinning Gdisk sprite at `center` with radius `radius` and angle `angle_rad`.
pub fn draw_spinning_disc(
    painter: &Painter,
    tex_id: TextureId,
    center: Pos2,
    radius: f32,
    angle_rad: f32,
    selected: bool,
    favorite: bool,
    tint: Color32,
) {
    // 1. Halo aura behind selected disc
    if selected {
        painter.circle_filled(
            center,
            radius * 1.18,
            Color32::from_rgba_unmultiplied(186, 86, 255, 58),
        );
        painter.circle_filled(
            center,
            radius * 1.07,
            Color32::from_rgba_unmultiplied(232, 148, 255, 65),
        );
    } else {
        painter.circle_filled(
            Pos2::new(center.x, center.y + 4.0),
            radius * 1.02,
            Color32::from_rgba_unmultiplied(0, 0, 0, 120),
        );
    }

    // 2. Rotated textured quad (smooth GPU spin!)
    let (s, c) = angle_rad.sin_cos();
    let corners = [
        (-radius, -radius, Pos2::new(0.0, 0.0)),
        (radius, -radius, Pos2::new(1.0, 0.0)),
        (radius, radius, Pos2::new(1.0, 1.0)),
        (-radius, radius, Pos2::new(0.0, 1.0)),
    ];

    let mut mesh = Mesh::with_texture(tex_id);
    for (lx, ly, uv) in corners {
        let px = center.x + lx * c - ly * s;
        let py = center.y + lx * s + ly * c;
        mesh.vertices.push(Vertex {
            pos: Pos2::new(px, py),
            uv,
            color: tint,
        });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(mesh));

    // 3. Crisp rim stroke + subtle specular ring
    painter.circle_stroke(
        center,
        radius * 0.98,
        Stroke::new(
            if selected { 2.4 } else { 1.2_f32 },
            if selected {
                PURPLE_LIGHT
            } else {
                Color32::from_rgba_unmultiplied(PURPLE_CORE.r(), PURPLE_CORE.g(), PURPLE_CORE.b(), 140)
            },
        ),
    );

    // Inner spindle hole metallic ring
    painter.circle_stroke(
        center,
        radius * 0.21,
        Stroke::new(
            1.4_f32,
            Color32::from_rgba_unmultiplied(236, 224, 255, if selected { 210 } else { 130 }),
        ),
    );

    // Favorite crimson Rize jewel pip
    if favorite {
        let badge = Pos2::new(center.x + radius * 0.68, center.y - radius * 0.68);
        painter.circle_filled(badge, 8.5, Color32::from_rgba_unmultiplied(20, 4, 34, 220));
        painter.circle_filled(badge, 5.2, CRIMSON_RIZE);
    }
}

/// Draw a flat rectangular cover card for optional Grid View mode.
#[allow(dead_code)]
pub fn draw_cover_card(
    painter: &Painter,
    rect: Rect,
    cover_tex: Option<TextureId>,
    disc_tex: TextureId,
    selected: bool,
    favorite: bool,
    spin: f32,
) {
    if selected {
        painter.rect_filled(
            rect.expand(4.0),
            12.0,
            Color32::from_rgba_unmultiplied(186, 92, 255, 70),
        );
    }
    painter.rect_filled(rect, 10.0, Color32::from_rgba_unmultiplied(22, 8, 44, 235));

    if let Some(tex) = cover_tex {
        let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
        painter.image(tex, rect.shrink(3.0), uv, Color32::WHITE);
    } else {
        draw_spinning_disc(
            painter,
            disc_tex,
            rect.center(),
            rect.width().min(rect.height()) * 0.36,
            spin,
            selected,
            false,
            Color32::WHITE,
        );
    }

    painter.rect_stroke(
        rect,
        10.0,
        Stroke::new(
            if selected { 2.4 } else { 1.2_f32 },
            if selected { PURPLE_LIGHT } else { PURPLE_CORE },
        ),
        egui::StrokeKind::Inside,
    );

    if favorite {
        let p = Pos2::new(rect.right() - 14.0, rect.top() + 14.0);
        painter.circle_filled(p, 7.0, Color32::from_rgba_unmultiplied(16, 4, 28, 220));
        painter.circle_filled(p, 4.5, CRIMSON_RIZE);
    }
}
