mod audio;
mod input;
mod levels;
mod raycast;

use std::{
    collections::VecDeque,
    f32::consts::{PI, TAU},
};

use audio::AudioSystem;
use input::{Controller, PadState};
use levels::{all_levels, Level, SpriteKind};
use macroquad::prelude::*;
use raycast::{Renderer, RENDER_H, RENDER_W};

const PLAYER_RADIUS: f32 = 0.22;
const MOVE_SPEED: f32 = 2.75;
const TURN_SPEED: f32 = 2.15;

fn window_conf() -> Conf {
    Conf {
        window_title: "Prism Vaults — Ray Caster".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        fullscreen: false,
        sample_count: 1,
        window_resizable: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Welcome,
    Playing,
    Victory,
}

struct Game {
    levels: Vec<Level>,
    level_index: usize,
    player: Vec2,
    angle: f32,
    total_crystals: usize,
    collected_crystals: usize,
    elapsed: f32,
    step_clock: f32,
    toast: Option<(&'static str, f32)>,
    paused: bool,
}

impl Game {
    fn new(levels: Vec<Level>) -> Self {
        let mut game = Self {
            levels,
            level_index: 0,
            player: Vec2::ZERO,
            angle: 0.0,
            total_crystals: 0,
            collected_crystals: 0,
            elapsed: 0.0,
            step_clock: 0.0,
            toast: None,
            paused: false,
        };
        game.reset(0);
        game
    }

    fn level(&self) -> &Level {
        &self.levels[self.level_index]
    }

    fn reset(&mut self, index: usize) {
        self.level_index = index.min(self.levels.len() - 1);
        let fresh = all_levels().remove(self.level_index);
        self.levels[self.level_index] = fresh;
        self.player = self.level().spawn;
        self.angle = spawn_angle(self.level());
        self.total_crystals = self.level().crystal_count();
        self.collected_crystals = 0;
        self.elapsed = 0.0;
        self.step_clock = 0.0;
        self.toast = Some(("Recolecta los 3 prismas y alcanza el portal", 4.0));
        self.paused = false;
    }

    fn crystals_left(&self) -> usize {
        self.level().crystal_count()
    }

    fn try_move(&mut self, movement: Vec2) -> bool {
        if movement.length_squared() <= 0.000001 {
            return false;
        }
        let steps = (movement.length() / 0.08).ceil().max(1.0) as usize;
        let step = movement / steps as f32;
        let mut moved = false;
        for _ in 0..steps {
            let candidate_x = vec2(self.player.x + step.x, self.player.y);
            if can_stand(self.level(), candidate_x) {
                self.player.x = candidate_x.x;
                moved = true;
            }
            let candidate_y = vec2(self.player.x, self.player.y + step.y);
            if can_stand(self.level(), candidate_y) {
                self.player.y = candidate_y.y;
                moved = true;
            }
        }
        moved
    }

    fn collect_nearby(&mut self) -> bool {
        let player = self.player;
        let mut collected = false;
        for sprite in &mut self.levels[self.level_index].sprites {
            if sprite.active
                && matches!(sprite.kind, SpriteKind::Crystal)
                && sprite.pos.distance(player) < 0.62
            {
                sprite.active = false;
                collected = true;
                self.collected_crystals += 1;
            }
        }
        if collected {
            self.toast = if self.crystals_left() == 0 {
                Some(("Portal desbloqueado - sigue su luz", 3.2))
            } else {
                Some(("Prisma recuperado", 2.0))
            };
        }
        collected
    }
}

fn spawn_angle(level: &Level) -> f32 {
    let origin = level.spawn;
    [(1_i32, 0_i32), (0, 1), (-1, 0), (0, -1)]
        .into_iter()
        .find_map(|(dx, dy)| {
            let x = origin.x.floor() as i32 + dx;
            let y = origin.y.floor() as i32 + dy;
            level.is_empty(x, y).then_some((dy as f32).atan2(dx as f32))
        })
        .unwrap_or(0.0)
}

fn can_stand(level: &Level, position: Vec2) -> bool {
    let r = PLAYER_RADIUS;
    [
        vec2(-r, -r),
        vec2(r, -r),
        vec2(-r, r),
        vec2(r, r),
        vec2(-r, 0.0),
        vec2(r, 0.0),
        vec2(0.0, -r),
        vec2(0.0, r),
    ]
    .into_iter()
    .all(|offset| {
        let sample = position + offset;
        level.is_empty(sample.x.floor() as i32, sample.y.floor() as i32)
    })
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut renderer = Renderer::new();
    let texture = Texture2D::from_rgba8(RENDER_W as u16, RENDER_H as u16, &renderer.pixels);
    texture.set_filter(FilterMode::Nearest);
    let mut game = Game::new(all_levels());
    let mut audio = AudioSystem::load().await;
    audio.start_music();
    let mut controller = Controller::new();
    let mut screen = Screen::Welcome;
    let mut selected_level = 0_usize;
    let autodemo = std::env::var_os("PRISM_AUTODEMO").is_some();
    let mut demo_clock = 0.0_f32;

    loop {
        let dt = get_frame_time().min(0.05);
        let time = get_time() as f32;
        let pad = controller.poll();
        if autodemo {
            demo_clock += dt;
        }

        match screen {
            Screen::Welcome => {
                if autodemo {
                    selected_level = ((demo_clock / 0.9) as usize).min(game.levels.len() - 1);
                    if demo_clock > 3.25 {
                        selected_level = 0;
                        game.reset(selected_level);
                        screen = Screen::Playing;
                        demo_clock = 0.0;
                    }
                } else {
                    selected_level = update_menu(selected_level, game.levels.len(), pad, &audio);
                    if is_key_pressed(KeyCode::Enter)
                        || is_key_pressed(KeyCode::Space)
                        || pad.confirm_pressed
                        || level_button_clicked(selected_level, game.levels.len())
                    {
                        game.reset(selected_level);
                        screen = Screen::Playing;
                        set_mouse_capture(true);
                        audio.menu();
                    }
                    if is_key_pressed(KeyCode::Key1) {
                        selected_level = 0;
                    }
                    if is_key_pressed(KeyCode::Key2) {
                        selected_level = 1;
                    }
                    if is_key_pressed(KeyCode::Key3) {
                        selected_level = 2;
                    }
                    if is_key_pressed(KeyCode::M) {
                        audio.toggle_music();
                    }
                    if is_key_pressed(KeyCode::N) {
                        audio.toggle_sfx();
                    }
                }
                draw_welcome(&game.levels, selected_level, &audio, pad.connected, time);
            }
            Screen::Playing => {
                if !autodemo {
                    if is_key_pressed(KeyCode::Escape) || pad.back_pressed {
                        game.paused = !game.paused;
                        set_mouse_capture(!game.paused);
                        audio.menu();
                    }
                    if is_key_pressed(KeyCode::M) {
                        audio.toggle_music();
                    }
                    if is_key_pressed(KeyCode::N) {
                        audio.toggle_sfx();
                    }
                    if is_key_pressed(KeyCode::R) {
                        game.reset(game.level_index);
                    }
                    if is_key_pressed(KeyCode::Tab) {
                        game.paused = true;
                        set_mouse_capture(false);
                        screen = Screen::Welcome;
                    }
                }

                if !game.paused {
                    game.elapsed += dt;
                    if autodemo {
                        update_autodemo(&mut game, dt, &audio);
                    } else {
                        update_player(&mut game, pad, dt, &audio);
                    }
                    if let Some((_, seconds)) = game.toast.as_mut() {
                        *seconds -= dt;
                        if *seconds <= 0.0 {
                            game.toast = None;
                        }
                    }
                    if game.collect_nearby() {
                        audio.collect();
                    }
                    if game.crystals_left() == 0 && game.player.distance(game.level().exit) < 0.65 {
                        screen = Screen::Victory;
                        set_mouse_capture(false);
                        audio.victory();
                        demo_clock = 0.0;
                    } else if game.crystals_left() > 0
                        && game.player.distance(game.level().exit) < 0.85
                    {
                        game.toast = Some(("El portal necesita todos los prismas", 1.0));
                    }
                }

                renderer.render(game.level(), game.player, game.angle, time);
                let frame_image = Image {
                    bytes: renderer.pixels.clone(),
                    width: RENDER_W as u16,
                    height: RENDER_H as u16,
                };
                texture.update(&frame_image);
                draw_world(&texture);
                draw_hud(&game, &audio, pad.connected);
                if game.paused {
                    draw_pause();
                }
            }
            Screen::Victory => {
                renderer.render(game.level(), game.player, game.angle, time);
                let frame_image = Image {
                    bytes: renderer.pixels.clone(),
                    width: RENDER_W as u16,
                    height: RENDER_H as u16,
                };
                texture.update(&frame_image);
                draw_world(&texture);
                draw_victory(&game, time);
                if autodemo {
                    if demo_clock > 4.0 {
                        break;
                    }
                } else {
                    if is_key_pressed(KeyCode::Enter)
                        || is_key_pressed(KeyCode::Space)
                        || pad.confirm_pressed
                    {
                        screen = Screen::Welcome;
                        selected_level = (game.level_index + 1) % game.levels.len();
                        audio.menu();
                    }
                    if is_key_pressed(KeyCode::R) {
                        game.reset(game.level_index);
                        screen = Screen::Playing;
                        set_mouse_capture(true);
                    }
                }
            }
        }

        next_frame().await;
    }
}

fn set_mouse_capture(captured: bool) {
    set_cursor_grab(captured);
    show_mouse(!captured);
}

fn update_menu(selected: usize, count: usize, pad: PadState, audio: &AudioSystem) -> usize {
    let previous = selected;
    let selected =
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) || pad.down_pressed {
            (selected + 1) % count
        } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || pad.up_pressed {
            (selected + count - 1) % count
        } else {
            selected
        };
    if selected != previous {
        audio.menu();
    }
    selected
}

fn level_button_clicked(selected: usize, count: usize) -> bool {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return false;
    }
    let (mx, my) = mouse_position();
    let card_w = (screen_width() * 0.72).min(820.0);
    let card_x = (screen_width() - card_w) * 0.5;
    for index in 0..count {
        let y = screen_height() * 0.40 + index as f32 * 76.0;
        if index == selected && mx >= card_x && mx <= card_x + card_w && my >= y && my <= y + 62.0 {
            return true;
        }
    }
    false
}

fn update_player(game: &mut Game, pad: PadState, dt: f32, audio: &AudioSystem) {
    let mut forward = 0.0;
    let mut strafe = 0.0;
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        forward += 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        forward -= 1.0;
    }
    if is_key_down(KeyCode::A) {
        strafe -= 1.0;
    }
    if is_key_down(KeyCode::D) {
        strafe += 1.0;
    }
    forward = (forward + pad.move_forward).clamp(-1.0, 1.0);
    strafe = (strafe + pad.strafe).clamp(-1.0, 1.0);

    let mut turn = pad.turn;
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::Q) {
        turn -= 1.0;
    }
    if is_key_down(KeyCode::Right) || is_key_down(KeyCode::E) {
        turn += 1.0;
    }
    let mouse = mouse_delta_position();
    game.angle = (game.angle + turn * TURN_SPEED * dt + mouse.x * 0.00245).rem_euclid(TAU);

    let direction = vec2(game.angle.cos(), game.angle.sin());
    let right = vec2(-direction.y, direction.x);
    let mut movement = direction * forward + right * strafe;
    if movement.length_squared() > 1.0 {
        movement = movement.normalize();
    }
    let moved = game.try_move(movement * MOVE_SPEED * dt);
    if moved {
        game.step_clock -= dt;
        if game.step_clock <= 0.0 {
            audio.step();
            game.step_clock = 0.39;
        }
    } else {
        game.step_clock = 0.0;
    }
}

fn update_autodemo(game: &mut Game, dt: f32, audio: &AudioSystem) {
    let goal = game
        .level()
        .sprites
        .iter()
        .find(|sprite| sprite.active && matches!(sprite.kind, SpriteKind::Crystal))
        .map_or(game.level().exit, |sprite| sprite.pos);
    let target = next_path_step(game.level(), game.player, goal).unwrap_or(goal);
    let offset = target - game.player;
    if offset.length_squared() < 0.0001 {
        return;
    }

    let desired_angle = offset.y.atan2(offset.x);
    let angle_delta = shortest_angle(game.angle, desired_angle);
    game.angle = (game.angle + angle_delta.clamp(-5.0 * dt, 5.0 * dt)).rem_euclid(TAU);
    let moved = game.try_move(offset.normalize() * 7.2 * dt);
    if moved {
        game.step_clock -= dt;
        if game.step_clock <= 0.0 {
            audio.step();
            game.step_clock = 0.32;
        }
    }
}

fn next_path_step(level: &Level, from: Vec2, to: Vec2) -> Option<Vec2> {
    let start = (from.x.floor() as usize, from.y.floor() as usize);
    let goal = (to.x.floor() as usize, to.y.floor() as usize);
    if start == goal {
        return Some(to);
    }
    let mut parents = vec![vec![None; level.width()]; level.height()];
    let mut queue = VecDeque::new();
    parents[start.1][start.0] = Some(start);
    queue.push_back(start);

    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == goal {
            break;
        }
        for (dx, dy) in [(1_i32, 0_i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx >= 0 && ny >= 0 && nx < level.width() as i32 && ny < level.height() as i32 {
                let next = (nx as usize, ny as usize);
                if parents[next.1][next.0].is_none() && level.is_empty(next.0 as i32, next.1 as i32)
                {
                    parents[next.1][next.0] = Some((x, y));
                    queue.push_back(next);
                }
            }
        }
    }
    parents[goal.1][goal.0]?;
    let mut step = goal;
    while let Some(parent) = parents[step.1][step.0] {
        if parent == start {
            return Some(vec2(step.0 as f32 + 0.5, step.1 as f32 + 0.5));
        }
        if parent == step {
            break;
        }
        step = parent;
    }
    None
}

fn draw_world(texture: &Texture2D) {
    draw_texture_ex(
        texture,
        0.0,
        0.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(screen_width(), screen_height())),
            ..Default::default()
        },
    );
    let scanline_alpha = if screen_height() > 600.0 {
        0.025
    } else {
        0.015
    };
    let mut y = 0.0;
    while y < screen_height() {
        draw_line(
            0.0,
            y,
            screen_width(),
            y,
            1.0,
            Color::new(0.0, 0.0, 0.0, scanline_alpha),
        );
        y += 4.0;
    }
    let center = vec2(screen_width() * 0.5, screen_height() * 0.5);
    draw_line(
        center.x - 7.0,
        center.y,
        center.x - 2.0,
        center.y,
        1.5,
        Color::new(1.0, 1.0, 1.0, 0.60),
    );
    draw_line(
        center.x + 2.0,
        center.y,
        center.x + 7.0,
        center.y,
        1.5,
        Color::new(1.0, 1.0, 1.0, 0.60),
    );
    draw_line(
        center.x,
        center.y - 7.0,
        center.x,
        center.y - 2.0,
        1.5,
        Color::new(1.0, 1.0, 1.0, 0.60),
    );
    draw_line(
        center.x,
        center.y + 2.0,
        center.x,
        center.y + 7.0,
        1.5,
        Color::new(1.0, 1.0, 1.0, 0.60),
    );
}

fn draw_hud(game: &Game, audio: &AudioSystem, controller_connected: bool) {
    let level = game.level();
    let scale = (screen_height() * 0.235 / level.height() as f32).clamp(3.2, 5.7);
    let map_w = level.width() as f32 * scale;
    let map_h = level.height() as f32 * scale;
    let map_x = screen_width() - map_w - 26.0;
    let map_y = 24.0;
    draw_panel(
        map_x - 10.0,
        map_y - 10.0,
        map_w + 20.0,
        map_h + 38.0,
        level.accent,
    );
    for (y, row) in level.map.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            let color = if tile == 0 {
                Color::new(0.04, 0.055, 0.075, 0.88)
            } else {
                minimap_material(tile)
            };
            draw_rectangle(
                map_x + x as f32 * scale,
                map_y + y as f32 * scale,
                scale.ceil(),
                scale.ceil(),
                color,
            );
        }
    }
    for sprite in &level.sprites {
        if sprite.active && matches!(sprite.kind, SpriteKind::Crystal) {
            draw_circle(
                map_x + sprite.pos.x * scale,
                map_y + sprite.pos.y * scale,
                2.2,
                level.accent,
            );
        }
    }
    let exit_color = if game.crystals_left() == 0 {
        GREEN
    } else {
        RED
    };
    draw_circle_lines(
        map_x + level.exit.x * scale,
        map_y + level.exit.y * scale,
        3.5,
        1.5,
        exit_color,
    );
    let px = map_x + game.player.x * scale;
    let py = map_y + game.player.y * scale;
    draw_circle(px, py, 3.2, WHITE);
    draw_line(
        px,
        py,
        px + game.angle.cos() * 9.0,
        py + game.angle.sin() * 9.0,
        2.0,
        level.accent,
    );
    draw_text(
        "MINIMAPA",
        map_x,
        map_y + map_h + 21.0,
        16.0,
        Color::new(0.78, 0.86, 0.95, 1.0),
    );

    draw_panel(22.0, 22.0, 280.0, 112.0, level.accent);
    draw_text(level.name, 38.0, 51.0, 24.0, WHITE);
    draw_text(
        format!(
            "PRISMAS  {}/{}",
            game.collected_crystals, game.total_crystals
        ),
        38.0,
        80.0,
        22.0,
        level.accent,
    );
    draw_text(
        format!("TIEMPO   {}", format_time(game.elapsed)),
        38.0,
        106.0,
        19.0,
        Color::new(0.78, 0.85, 0.93, 1.0),
    );

    let fps = get_fps();
    let fps_color = if fps >= 15 { GREEN } else { ORANGE };
    draw_text(format!("FPS {fps}"), 38.0, 128.0, 16.0, fps_color);

    let status = format!(
        "M MUSICA {}   N SFX {}   {}",
        if audio.music_enabled() { "ON" } else { "OFF" },
        if audio.sfx_enabled() { "ON" } else { "OFF" },
        if controller_connected {
            "CONTROL CONECTADO"
        } else {
            "TECLADO + MOUSE"
        }
    );
    draw_text(
        &status,
        24.0,
        screen_height() - 21.0,
        17.0,
        Color::new(0.72, 0.78, 0.86, 0.9),
    );

    if let Some((message, _)) = game.toast {
        let width = measure_text(message, None, 24, 1.0).width + 44.0;
        let x = (screen_width() - width) * 0.5;
        draw_panel(x, screen_height() - 92.0, width, 48.0, level.accent);
        draw_text(message, x + 22.0, screen_height() - 61.0, 24.0, WHITE);
    }
}

fn draw_welcome(levels: &[Level], selected: usize, audio: &AudioSystem, pad: bool, time: f32) {
    clear_background(Color::new(0.012, 0.016, 0.04, 1.0));
    for i in 0..110 {
        let x = ((i * 197) % 997) as f32 / 997.0 * screen_width();
        let y = ((i * 389) % 991) as f32 / 991.0 * screen_height();
        let twinkle = 0.25 + ((time * 1.7 + i as f32).sin() + 1.0) * 0.25;
        draw_circle(
            x,
            y,
            1.0 + (i % 3) as f32 * 0.35,
            Color::new(0.55, 0.72, 1.0, twinkle),
        );
    }
    let glow = Color::new(0.54, 0.23, 0.95, 0.07);
    for radius in (80..420).step_by(45).rev() {
        draw_circle(
            screen_width() * 0.5,
            screen_height() * 0.18,
            radius as f32,
            glow,
        );
    }
    centered_text("PRISM VAULTS", screen_height() * 0.135, 58, WHITE);
    centered_text(
        "RAY CASTER",
        screen_height() * 0.195,
        24,
        Color::new(0.66, 0.43, 1.0, 1.0),
    );
    centered_text(
        "ELIGE UNA BOVEDA",
        screen_height() * 0.31,
        20,
        Color::new(0.70, 0.77, 0.90, 1.0),
    );

    let card_w = (screen_width() * 0.72).min(820.0);
    let card_x = (screen_width() - card_w) * 0.5;
    for (index, level) in levels.iter().enumerate() {
        let y = screen_height() * 0.40 + index as f32 * 76.0;
        let active = index == selected;
        draw_rectangle(
            card_x,
            y,
            card_w,
            62.0,
            if active {
                Color::new(level.accent.r, level.accent.g, level.accent.b, 0.19)
            } else {
                Color::new(0.04, 0.055, 0.09, 0.84)
            },
        );
        draw_rectangle_lines(
            card_x,
            y,
            card_w,
            62.0,
            if active { 2.5 } else { 1.0 },
            if active {
                level.accent
            } else {
                Color::new(0.20, 0.25, 0.36, 1.0)
            },
        );
        draw_text(
            format!("0{}", index + 1),
            card_x + 20.0,
            y + 39.0,
            25.0,
            level.accent,
        );
        draw_text(level.name, card_x + 69.0, y + 29.0, 22.0, WHITE);
        draw_text(
            level.subtitle,
            card_x + 69.0,
            y + 50.0,
            16.0,
            Color::new(0.63, 0.70, 0.81, 1.0),
        );
        draw_text(
            "31 x 31",
            card_x + card_w - 84.0,
            y + 38.0,
            16.0,
            Color::new(0.63, 0.70, 0.81, 1.0),
        );
    }
    centered_text(
        "W/S o flechas para elegir  |  ENTER para entrar",
        screen_height() - 91.0,
        18,
        Color::new(0.75, 0.80, 0.90, 1.0),
    );
    centered_text(
        &format!(
            "{}  |  Musica: {}",
            if pad {
                "Control detectado"
            } else {
                "Control compatible"
            },
            audio.music_label()
        ),
        screen_height() - 56.0,
        15,
        Color::new(0.47, 0.55, 0.68, 1.0),
    );
}

fn draw_pause() {
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.005, 0.008, 0.018, 0.76),
    );
    let w = (screen_width() * 0.55).min(620.0);
    let h = 310.0;
    let x = (screen_width() - w) * 0.5;
    let y = (screen_height() - h) * 0.5;
    draw_panel(x, y, w, h, Color::new(0.64, 0.38, 1.0, 1.0));
    centered_text("PAUSA", y + 60.0, 38, WHITE);
    centered_text("W/S  avanzar y retroceder", y + 112.0, 20, LIGHTGRAY);
    centered_text("A/D  movimiento lateral", y + 142.0, 20, LIGHTGRAY);
    centered_text("Mouse o flechas  rotar", y + 172.0, 20, LIGHTGRAY);
    centered_text(
        "ESC  continuar   |   TAB  menu",
        y + 218.0,
        18,
        Color::new(0.78, 0.65, 1.0, 1.0),
    );
    centered_text(
        "R reinicia   |   M musica   |   N efectos",
        y + 251.0,
        17,
        Color::new(0.64, 0.70, 0.81, 1.0),
    );
}

fn draw_victory(game: &Game, time: f32) {
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.005, 0.012, 0.025, 0.78),
    );
    let pulse = ((time * 2.0).sin() + 1.0) * 0.5;
    for i in 0..12 {
        let angle = i as f32 / 12.0 * TAU + time * 0.1;
        let radius = 110.0 + i as f32 * 9.0;
        draw_circle(
            screen_width() * 0.5 + angle.cos() * radius,
            screen_height() * 0.36 + angle.sin() * radius * 0.45,
            3.0 + pulse * 3.0,
            game.level().accent,
        );
    }
    centered_text("BOVEDA RESTAURADA", screen_height() * 0.31, 49, WHITE);
    centered_text(
        game.level().name,
        screen_height() * 0.39,
        23,
        game.level().accent,
    );
    let box_w = 430.0;
    let box_x = (screen_width() - box_w) * 0.5;
    draw_panel(
        box_x,
        screen_height() * 0.46,
        box_w,
        112.0,
        game.level().accent,
    );
    centered_text(
        &format!("TIEMPO  {}", format_time(game.elapsed)),
        screen_height() * 0.515,
        28,
        WHITE,
    );
    centered_text(
        &format!(
            "PRISMAS  {}/{}",
            game.collected_crystals, game.total_crystals
        ),
        screen_height() * 0.56,
        21,
        Color::new(0.75, 0.82, 0.92, 1.0),
    );
    centered_text(
        "ENTER: elegir otra boveda   |   R: repetir",
        screen_height() * 0.72,
        19,
        LIGHTGRAY,
    );
}

fn draw_panel(x: f32, y: f32, width: f32, height: f32, accent: Color) {
    draw_rectangle(x, y, width, height, Color::new(0.01, 0.018, 0.038, 0.86));
    draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.5,
        Color::new(accent.r, accent.g, accent.b, 0.75),
    );
    draw_line(x + 8.0, y + 7.0, x + 42.0, y + 7.0, 2.0, accent);
    draw_line(
        x + width - 42.0,
        y + height - 7.0,
        x + width - 8.0,
        y + height - 7.0,
        2.0,
        accent,
    );
}

fn centered_text(text: &str, y: f32, size: u16, color: Color) {
    let dimensions = measure_text(text, None, size, 1.0);
    draw_text(
        text,
        (screen_width() - dimensions.width) * 0.5,
        y,
        size as f32,
        color,
    );
}

fn minimap_material(material: u8) -> Color {
    match material {
        1 => Color::new(0.65, 0.12, 0.18, 0.94),
        2 => Color::new(0.68, 0.72, 0.80, 0.94),
        3 => Color::new(0.47, 0.23, 0.06, 0.94),
        4 => Color::new(0.04, 0.66, 0.58, 0.94),
        5 => Color::new(0.57, 0.15, 0.82, 0.94),
        6 => Color::new(0.08, 0.30, 0.78, 0.94),
        7 => Color::new(0.93, 0.28, 0.025, 0.94),
        _ => Color::new(0.15, 0.70, 0.82, 0.94),
    }
}

fn format_time(seconds: f32) -> String {
    let total = seconds.max(0.0) as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}

#[allow(dead_code)]
fn shortest_angle(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collision_stops_large_movements_at_the_border() {
        let mut game = Game::new(all_levels());
        assert!(can_stand(game.level(), game.player));
        game.try_move(vec2(-8.0, 0.0));
        assert!(game.player.x >= 1.0 + PLAYER_RADIUS);
        assert!(can_stand(game.level(), game.player));
    }

    #[test]
    fn crystals_unlock_the_exit_condition() {
        let mut game = Game::new(all_levels());
        let crystal_positions: Vec<Vec2> = game
            .level()
            .sprites
            .iter()
            .filter(|sprite| matches!(sprite.kind, SpriteKind::Crystal))
            .map(|sprite| sprite.pos)
            .collect();
        for position in crystal_positions {
            game.player = position;
            assert!(game.collect_nearby());
        }
        assert_eq!(game.collected_crystals, game.total_crystals);
        assert_eq!(game.crystals_left(), 0);
    }
}
