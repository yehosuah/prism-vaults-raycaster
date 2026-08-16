use macroquad::prelude::{Color, Vec2};

use crate::levels::{Level, Sprite, SpriteKind};

pub const RENDER_W: usize = 400;
pub const RENDER_H: usize = 225;
const FOV_PLANE: f32 = 0.66;

pub struct Renderer {
    pub pixels: Vec<u8>,
    z_buffer: Vec<f32>,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; RENDER_W * RENDER_H * 4],
            z_buffer: vec![f32::INFINITY; RENDER_W],
        }
    }

    pub fn render(&mut self, level: &Level, player: Vec2, angle: f32, time: f32) {
        self.draw_background(level);
        let direction = Vec2::new(angle.cos(), angle.sin());
        let plane = Vec2::new(-direction.y * FOV_PLANE, direction.x * FOV_PLANE);

        for x in 0..RENDER_W {
            let camera_x = 2.0 * x as f32 / RENDER_W as f32 - 1.0;
            let ray = direction + plane * camera_x;
            let mut map_x = player.x.floor() as i32;
            let mut map_y = player.y.floor() as i32;
            let delta_x = if ray.x.abs() < 0.00001 {
                1.0e30
            } else {
                (1.0 / ray.x).abs()
            };
            let delta_y = if ray.y.abs() < 0.00001 {
                1.0e30
            } else {
                (1.0 / ray.y).abs()
            };
            let (step_x, mut side_x) = if ray.x < 0.0 {
                (-1, (player.x - map_x as f32) * delta_x)
            } else {
                (1, (map_x as f32 + 1.0 - player.x) * delta_x)
            };
            let (step_y, mut side_y) = if ray.y < 0.0 {
                (-1, (player.y - map_y as f32) * delta_y)
            } else {
                (1, (map_y as f32 + 1.0 - player.y) * delta_y)
            };

            let (material, side) = loop {
                let side = if side_x < side_y {
                    side_x += delta_x;
                    map_x += step_x;
                    0
                } else {
                    side_y += delta_y;
                    map_y += step_y;
                    1
                };
                let tile = level.tile(map_x, map_y);
                if tile != 0 {
                    break (tile, side);
                }
            };

            let distance = if side == 0 {
                (map_x as f32 - player.x + (1 - step_x) as f32 * 0.5) / ray.x
            } else {
                (map_y as f32 - player.y + (1 - step_y) as f32 * 0.5) / ray.y
            }
            .max(0.001);
            self.z_buffer[x] = distance;

            let line_height = (RENDER_H as f32 / distance) as i32;
            let draw_start = (-line_height / 2 + RENDER_H as i32 / 2).max(0);
            let draw_end = (line_height / 2 + RENDER_H as i32 / 2).min(RENDER_H as i32 - 1);
            let wall_x = if side == 0 {
                player.y + distance * ray.y
            } else {
                player.x + distance * ray.x
            };
            let mut texture_x = wall_x - wall_x.floor();
            if (side == 0 && ray.x > 0.0) || (side == 1 && ray.y < 0.0) {
                texture_x = 1.0 - texture_x;
            }

            for y in draw_start..=draw_end {
                let texture_y = (y - (-line_height / 2 + RENDER_H as i32 / 2)) as f32
                    / line_height.max(1) as f32;
                let mut color = wall_texture(material, texture_x, texture_y, time);
                if side == 1 {
                    color = shade(color, 0.74);
                }
                let fog = (1.0 / (1.0 + distance * distance * 0.018)).clamp(0.22, 1.0);
                color = shade(color, fog);
                self.put_pixel(x, y as usize, color);
            }
        }

        let mut sprites: Vec<(f32, &Sprite)> = level
            .sprites
            .iter()
            .filter(|sprite| sprite.active)
            .map(|sprite| ((sprite.pos - player).length_squared(), sprite))
            .collect();
        sprites.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, sprite) in sprites {
            self.draw_sprite(sprite, player, direction, plane, time, level.accent);
        }

        self.draw_vignette();
    }

    fn draw_background(&mut self, level: &Level) {
        for y in 0..RENDER_H {
            let horizon_distance = ((y as f32 - RENDER_H as f32 * 0.5).abs()
                / (RENDER_H as f32 * 0.5))
                .clamp(0.0, 1.0);
            let base = if y < RENDER_H / 2 {
                mix(
                    level.ceiling,
                    Color::new(0.005, 0.008, 0.018, 1.0),
                    horizon_distance * 0.7,
                )
            } else {
                let stripe = if (y / 9) % 2 == 0 { 1.0 } else { 0.88 };
                shade(level.floor, stripe * (0.62 + horizon_distance * 0.38))
            };
            for x in 0..RENDER_W {
                let star = y < RENDER_H / 2 && ((x * 97 + y * 57 + x * y * 3) % 997 == 0);
                self.put_pixel(
                    x,
                    y,
                    if star {
                        shade(level.accent, 0.65)
                    } else {
                        base
                    },
                );
            }
        }
    }

    fn draw_sprite(
        &mut self,
        sprite: &Sprite,
        player: Vec2,
        direction: Vec2,
        plane: Vec2,
        time: f32,
        accent: Color,
    ) {
        let relative = sprite.pos - player;
        let determinant = plane.x * direction.y - direction.x * plane.y;
        if determinant.abs() < 0.00001 {
            return;
        }
        let inverse = 1.0 / determinant;
        let transform_x = inverse * (direction.y * relative.x - direction.x * relative.y);
        let transform_y = inverse * (-plane.y * relative.x + plane.x * relative.y);
        if transform_y <= 0.08 {
            return;
        }

        let pulse = 1.0 + (time * 3.0 + sprite.phase).sin() * 0.08;
        let scale = match sprite.kind {
            SpriteKind::Crystal => 0.72,
            SpriteKind::Wisp => 0.60,
            SpriteKind::Portal => 1.12,
        } * pulse;
        let screen_x = (RENDER_W as f32 * 0.5 * (1.0 + transform_x / transform_y)) as i32;
        let height = ((RENDER_H as f32 / transform_y).abs() * scale) as i32;
        let width = height;
        let bob = ((time * 2.5 + sprite.phase).sin() * 4.0) as i32;
        let start_y = (-height / 2 + RENDER_H as i32 / 2 + bob).max(0);
        let end_y = (height / 2 + RENDER_H as i32 / 2 + bob).min(RENDER_H as i32 - 1);
        let start_x = (-width / 2 + screen_x).max(0);
        let end_x = (width / 2 + screen_x).min(RENDER_W as i32 - 1);

        for stripe in start_x..=end_x {
            if transform_y >= self.z_buffer[stripe as usize] {
                continue;
            }
            let u = (stripe - (-width / 2 + screen_x)) as f32 / width.max(1) as f32;
            for y in start_y..=end_y {
                let v =
                    (y - (-height / 2 + RENDER_H as i32 / 2 + bob)) as f32 / height.max(1) as f32;
                if let Some(color) = sprite_pixel(sprite.kind, u, v, time, sprite.phase, accent) {
                    let fog = (1.0 / (1.0 + transform_y * transform_y * 0.012)).clamp(0.35, 1.0);
                    self.blend_pixel(stripe as usize, y as usize, shade(color, fog));
                }
            }
        }
    }

    fn draw_vignette(&mut self) {
        let center_x = RENDER_W as f32 * 0.5;
        let center_y = RENDER_H as f32 * 0.5;
        for y in 0..RENDER_H {
            for x in 0..RENDER_W {
                let dx = (x as f32 - center_x) / center_x;
                let dy = (y as f32 - center_y) / center_y;
                let darkness = ((dx * dx + dy * dy) * 0.20).clamp(0.0, 0.32);
                let idx = (y * RENDER_W + x) * 4;
                self.pixels[idx] = (self.pixels[idx] as f32 * (1.0 - darkness)) as u8;
                self.pixels[idx + 1] = (self.pixels[idx + 1] as f32 * (1.0 - darkness)) as u8;
                self.pixels[idx + 2] = (self.pixels[idx + 2] as f32 * (1.0 - darkness)) as u8;
            }
        }
    }

    fn put_pixel(&mut self, x: usize, y: usize, color: Color) {
        let idx = (y * RENDER_W + x) * 4;
        self.pixels[idx] = (color.r.clamp(0.0, 1.0) * 255.0) as u8;
        self.pixels[idx + 1] = (color.g.clamp(0.0, 1.0) * 255.0) as u8;
        self.pixels[idx + 2] = (color.b.clamp(0.0, 1.0) * 255.0) as u8;
        self.pixels[idx + 3] = 255;
    }

    fn blend_pixel(&mut self, x: usize, y: usize, color: Color) {
        let alpha = color.a.clamp(0.0, 1.0);
        let idx = (y * RENDER_W + x) * 4;
        self.pixels[idx] = (self.pixels[idx] as f32 * (1.0 - alpha)
            + color.r.clamp(0.0, 1.0) * 255.0 * alpha) as u8;
        self.pixels[idx + 1] = (self.pixels[idx + 1] as f32 * (1.0 - alpha)
            + color.g.clamp(0.0, 1.0) * 255.0 * alpha) as u8;
        self.pixels[idx + 2] = (self.pixels[idx + 2] as f32 * (1.0 - alpha)
            + color.b.clamp(0.0, 1.0) * 255.0 * alpha) as u8;
    }
}

fn wall_texture(material: u8, u: f32, v: f32, time: f32) -> Color {
    let mortar = |grid_x: f32, grid_y: f32, thickness: f32| {
        u.mul_add(grid_x, 0.0).fract() < thickness || v.mul_add(grid_y, 0.0).fract() < thickness
    };
    let noise = (((u * 83.0 + v * 149.0).sin() * 43_758.547).fract().abs() - 0.5) * 0.09;
    match material {
        1 => {
            let offset_u = u + if (v * 8.0) as i32 % 2 == 0 {
                0.0
            } else {
                0.125
            };
            if offset_u.mul_add(4.0, 0.0).fract() < 0.055 || (v * 8.0).fract() < 0.08 {
                Color::new(0.10, 0.035, 0.05, 1.0)
            } else {
                Color::new(0.62 + noise, 0.10 + noise, 0.16 + noise, 1.0)
            }
        }
        2 => {
            let vein = ((u * 17.0 + (v * 11.0).sin()).sin()).abs() < 0.10;
            if vein {
                Color::new(0.35, 0.40, 0.49, 1.0)
            } else {
                Color::new(0.72 + noise, 0.76 + noise, 0.82 + noise, 1.0)
            }
        }
        3 => {
            if (u * 10.0).fract() < 0.08 {
                Color::new(0.12, 0.055, 0.018, 1.0)
            } else {
                let grain = ((v * 28.0 + u * 8.0).sin() + 1.0) * 0.05;
                Color::new(0.42 + grain, 0.19 + grain * 0.5, 0.045, 1.0)
            }
        }
        4 => {
            let block = mortar(5.0, 5.0, 0.075);
            if block {
                Color::new(0.015, 0.12, 0.12, 1.0)
            } else {
                Color::new(0.04, 0.67 + noise, 0.58 + noise, 1.0)
            }
        }
        5 => {
            let diamond = ((u - 0.5).abs() + ((v * 4.0).fract() - 0.5).abs()) < 0.20;
            if diamond {
                Color::new(0.78, 0.25, 0.98, 1.0)
            } else {
                Color::new(0.18 + noise, 0.035, 0.31 + noise, 1.0)
            }
        }
        6 => {
            let band = (v * 12.0).fract();
            if !(0.10..=0.88).contains(&band) {
                Color::new(0.03, 0.09, 0.28, 1.0)
            } else {
                Color::new(0.05 + noise, 0.27 + noise, 0.78 + noise, 1.0)
            }
        }
        7 => {
            let glow = ((u * 13.0 + time * 0.5).sin() * (v * 9.0).cos()).abs();
            Color::new(0.70 + glow * 0.28, 0.14 + glow * 0.22, 0.015, 1.0)
        }
        _ => {
            let rune =
                ((u * 8.0).fract() - 0.5).abs() < 0.07 || ((v * 8.0).fract() - 0.5).abs() < 0.07;
            if rune {
                Color::new(0.70, 0.97, 1.0, 1.0)
            } else {
                Color::new(0.08 + noise, 0.43 + noise, 0.58 + noise, 1.0)
            }
        }
    }
}

fn sprite_pixel(
    kind: SpriteKind,
    u: f32,
    v: f32,
    time: f32,
    phase: f32,
    accent: Color,
) -> Option<Color> {
    let x = u * 2.0 - 1.0;
    let y = v * 2.0 - 1.0;
    match kind {
        SpriteKind::Crystal => {
            let crystal = x.abs() < (0.42 * (1.0 - y.abs() * 0.48)) && y.abs() < 0.80;
            if !crystal {
                return None;
            }
            let edge = (x.abs() / (0.42 * (1.0 - y.abs() * 0.48))).clamp(0.0, 1.0);
            let shimmer = ((time * 5.0 + phase + u * 8.0).sin() + 1.0) * 0.12;
            Some(Color::new(
                (accent.r + shimmer + (1.0 - edge) * 0.15).min(1.0),
                (accent.g + shimmer).min(1.0),
                (accent.b + shimmer).min(1.0),
                0.93,
            ))
        }
        SpriteKind::Wisp => {
            let radius = (x * x + y * y).sqrt();
            let flicker = 0.48 + (time * 6.0 + phase + y * 4.0).sin() * 0.07;
            if radius > flicker || (y > 0.15 && x.abs() > 0.26 * (1.0 - y)) {
                return None;
            }
            let alpha = ((flicker - radius) * 3.0).clamp(0.0, 0.82);
            Some(Color::new(0.20, 0.82, 1.0, alpha))
        }
        SpriteKind::Portal => {
            let radius = (x * x + y * y * 0.72).sqrt();
            let ring = (radius - (0.60 + (time * 2.0 + phase).sin() * 0.025)).abs();
            if ring < 0.13 {
                let glow = (1.0 - ring / 0.13).clamp(0.0, 1.0);
                Some(Color::new(
                    (accent.r + glow * 0.2).min(1.0),
                    (accent.g + glow * 0.35).min(1.0),
                    (accent.b + glow * 0.25).min(1.0),
                    0.75 + glow * 0.2,
                ))
            } else if radius < 0.54 {
                let swirl = ((x.atan2(y) * 5.0 - time * 4.0 + radius * 11.0).sin() + 1.0) * 0.5;
                Some(Color::new(
                    0.05,
                    0.12 + swirl * 0.20,
                    0.25 + swirl * 0.35,
                    0.46,
                ))
            } else {
                None
            }
        }
    }
}

fn shade(color: Color, factor: f32) -> Color {
    Color::new(
        color.r * factor,
        color.g * factor,
        color.b * factor,
        color.a,
    )
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r * (1.0 - t) + b.r * t,
        a.g * (1.0 - t) + b.g * t,
        a.b * (1.0 - t) + b.b * t,
        1.0,
    )
}
