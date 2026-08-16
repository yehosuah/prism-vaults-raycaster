use std::collections::VecDeque;

use macroquad::prelude::{vec2, Color, Vec2};

#[derive(Clone, Copy, Debug)]
pub enum SpriteKind {
    Crystal,
    Wisp,
    Portal,
}

#[derive(Clone, Debug)]
pub struct Sprite {
    pub pos: Vec2,
    pub kind: SpriteKind,
    pub active: bool,
    pub phase: f32,
}

#[derive(Clone)]
pub struct Level {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub map: Vec<Vec<u8>>,
    pub spawn: Vec2,
    pub exit: Vec2,
    pub sprites: Vec<Sprite>,
    pub ceiling: Color,
    pub floor: Color,
    pub accent: Color,
}

impl Level {
    pub fn width(&self) -> usize {
        self.map.first().map_or(0, Vec::len)
    }

    pub fn height(&self) -> usize {
        self.map.len()
    }

    pub fn tile(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.width() as i32 || y >= self.height() as i32 {
            return 1;
        }
        self.map[y as usize][x as usize]
    }

    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        self.tile(x, y) == 0
    }

    pub fn crystal_count(&self) -> usize {
        self.sprites
            .iter()
            .filter(|s| s.active && matches!(s.kind, SpriteKind::Crystal))
            .count()
    }
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 32) as u32
    }

    fn index(&mut self, len: usize) -> usize {
        (self.next() as usize) % len
    }
}

fn generated_maze(seed: u64, theme: usize) -> Level {
    const W: usize = 31;
    const H: usize = 31;
    let mut map = vec![vec![1_u8; W]; H];
    let mut visited = vec![vec![false; W]; H];
    let mut rng = Lcg(seed);
    let mut stack = vec![(1_usize, 1_usize)];
    map[1][1] = 0;
    visited[1][1] = true;

    while let Some(&(cx, cy)) = stack.last() {
        let mut neighbors = Vec::with_capacity(4);
        for (dx, dy) in [(2_i32, 0_i32), (-2, 0), (0, 2), (0, -2)] {
            let nx = cx as i32 + dx;
            let ny = cy as i32 + dy;
            if nx > 0
                && ny > 0
                && nx < (W - 1) as i32
                && ny < (H - 1) as i32
                && !visited[ny as usize][nx as usize]
            {
                neighbors.push((nx as usize, ny as usize));
            }
        }

        if neighbors.is_empty() {
            stack.pop();
        } else {
            let (nx, ny) = neighbors[rng.index(neighbors.len())];
            map[(cy + ny) / 2][(cx + nx) / 2] = 0;
            map[ny][nx] = 0;
            visited[ny][nx] = true;
            stack.push((nx, ny));
        }
    }

    // Abre plazas tematicas sin romper el borde ni la conectividad del laberinto.
    let room_centers = match theme {
        0 => [(7, 7), (21, 9), (15, 23)],
        1 => [(9, 21), (23, 21), (19, 7)],
        _ => [(7, 19), (17, 15), (23, 7)],
    };
    for (cx, cy) in room_centers {
        for row in map.iter_mut().take(cy + 2).skip(cy - 1) {
            for tile in row.iter_mut().take(cx + 2).skip(cx - 1) {
                *tile = 0;
            }
        }
    }

    // Asigna ocho materiales diferentes por regiones. Cada ID tiene textura propia.
    for (y, row) in map.iter_mut().enumerate() {
        for (x, tile) in row.iter_mut().enumerate() {
            if *tile != 0 {
                let region = (x / 4 + 2 * (y / 5) + theme * 3) % 8;
                *tile = 1 + region as u8;
            }
        }
    }

    let distances = bfs_distances(&map, (1, 1));
    let mut reachable: Vec<(usize, usize, i32)> = distances
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(x, &distance)| (distance >= 0).then_some((x, y, distance)))
        })
        .collect();
    reachable.sort_by_key(|&(_, _, distance)| distance);

    let &(exit_x, exit_y, _) = reachable.last().expect("maze must contain cells");
    let mut sprites = Vec::new();
    for (ordinal, fraction) in [0.28, 0.48, 0.68].into_iter().enumerate() {
        let idx = ((reachable.len() - 1) as f32 * fraction) as usize;
        let (x, y, _) = reachable[idx];
        sprites.push(Sprite {
            pos: vec2(x as f32 + 0.5, y as f32 + 0.5),
            kind: SpriteKind::Crystal,
            active: true,
            phase: ordinal as f32 * 1.7 + theme as f32,
        });
    }

    for (ordinal, fraction) in [0.38, 0.58, 0.82].into_iter().enumerate() {
        let idx = ((reachable.len() - 1) as f32 * fraction) as usize;
        let (x, y, _) = reachable[idx];
        sprites.push(Sprite {
            pos: vec2(x as f32 + 0.5, y as f32 + 0.5),
            kind: SpriteKind::Wisp,
            active: true,
            phase: ordinal as f32 * 2.1 + seed as f32 * 0.001,
        });
    }

    let exit = vec2(exit_x as f32 + 0.5, exit_y as f32 + 0.5);
    sprites.push(Sprite {
        pos: exit,
        kind: SpriteKind::Portal,
        active: true,
        phase: theme as f32,
    });

    let (name, subtitle, ceiling, floor, accent) = match theme {
        0 => (
            "BOVEDA AMATISTA",
            "Cristales bajo un cielo violeta",
            Color::new(0.055, 0.035, 0.12, 1.0),
            Color::new(0.07, 0.045, 0.09, 1.0),
            Color::new(0.72, 0.35, 1.0, 1.0),
        ),
        1 => (
            "JARDIN SUMERGIDO",
            "Ruinas que respiran luz turquesa",
            Color::new(0.015, 0.10, 0.12, 1.0),
            Color::new(0.025, 0.075, 0.07, 1.0),
            Color::new(0.15, 0.95, 0.78, 1.0),
        ),
        _ => (
            "FORJA SOLAR",
            "El ultimo santuario de prismas",
            Color::new(0.12, 0.035, 0.02, 1.0),
            Color::new(0.10, 0.045, 0.02, 1.0),
            Color::new(1.0, 0.48, 0.12, 1.0),
        ),
    };

    Level {
        name,
        subtitle,
        map,
        spawn: vec2(1.5, 1.5),
        exit,
        sprites,
        ceiling,
        floor,
        accent,
    }
}

fn bfs_distances(map: &[Vec<u8>], start: (usize, usize)) -> Vec<Vec<i32>> {
    let height = map.len();
    let width = map[0].len();
    let mut distances = vec![vec![-1; width]; height];
    let mut queue = VecDeque::new();
    distances[start.1][start.0] = 0;
    queue.push_back(start);

    while let Some((x, y)) = queue.pop_front() {
        let next_distance = distances[y][x] + 1;
        for (dx, dy) in [(1_i32, 0_i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx >= 0 && ny >= 0 && nx < width as i32 && ny < height as i32 {
                let (ux, uy) = (nx as usize, ny as usize);
                if map[uy][ux] == 0 && distances[uy][ux] == -1 {
                    distances[uy][ux] = next_distance;
                    queue.push_back((ux, uy));
                }
            }
        }
    }
    distances
}

pub fn all_levels() -> Vec<Level> {
    vec![
        generated_maze(0xA11C_E551, 0),
        generated_maze(0xB10E_2026, 1),
        generated_maze(0xF0A6_E777, 2),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_large_closed_and_solvable() {
        for level in all_levels() {
            assert!(level.width() >= 24 && level.height() >= 24);
            assert!(level.map[0].iter().all(|&tile| tile != 0));
            assert!(level.map[level.height() - 1].iter().all(|&tile| tile != 0));
            assert!((0..level.height()).all(|y| level.map[y][0] != 0));
            assert!((0..level.height()).all(|y| level.map[y][level.width() - 1] != 0));
            assert_eq!(level.crystal_count(), 3);
            let distances = bfs_distances(&level.map, (1, 1));
            assert!(distances[level.exit.y as usize][level.exit.x as usize] > 0);
        }
    }

    #[test]
    fn all_wall_materials_are_present() {
        for level in all_levels() {
            for material in 1..=8 {
                assert!(level.map.iter().flatten().any(|&tile| tile == material));
            }
        }
    }
}
