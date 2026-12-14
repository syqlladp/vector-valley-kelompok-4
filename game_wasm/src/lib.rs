mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 320;
const HEIGHT: usize = 224;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// 0 = Rumput, 1 = Pagar, 2 = Lantai Es, 3 = Wind Zone, 4 = Pohon Apel, 5 = Bunga
const MAP: [[u8; 20]; 14] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 5, 0, 0, 1, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 5, 0, 1],
    [1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 1],
    [1, 0, 1, 4, 5, 0, 0, 0, 1, 2, 2, 2, 0, 0, 1, 0, 5, 0, 0, 1],
    [1, 0, 1, 0, 1, 1, 1, 1, 1, 2, 2, 2, 1, 0, 1, 0, 1, 1, 0, 1],
    [1, 0, 0, 0, 1, 3, 3, 3, 1, 0, 0, 0, 1, 0, 0, 0, 1, 4, 0, 1],
    [1, 1, 1, 0, 1, 3, 3, 3, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 5, 0, 1, 1, 1, 3, 1, 0, 1],
    [1, 0, 1, 2, 2, 2, 1, 0, 1, 0, 0, 0, 0, 1, 4, 1, 3, 1, 0, 1],
    [1, 0, 1, 2, 2, 2, 0, 0, 1, 0, 5, 1, 0, 0, 0, 1, 3, 1, 0, 1],
    [1, 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 1, 0, 1, 3, 1, 0, 1],
    [1, 4, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 5, 4, 0, 0, 0, 0, 5, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    trainer_start: Vec2,
    trainer_end: Vec2,
    trainer_speed: f32,
    spotted: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(96.0, 112.0),
            trainer_dir: Vec2::new(1.0, 0.0),
            trainer_start: Vec2::new(96.0, 112.0),
            trainer_end: Vec2::new(224.0, 112.0),
            trainer_speed: 1.0,
            spotted: false,
            input_mask: 0,
        };

        if engine.hits_wall(pos_x, pos_y){
            engine.player_pos = Vec2::new(32.0, 16.0);
        }

        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn get_trainer_x(&self) -> f32 {
        self.trainer_pos.x
    }

    pub fn get_trainer_y(&self) -> f32 {
        self.trainer_pos.y
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        let wind = Vec2::new(0.5, 0.0);

        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }
        if tile == 3 {
            self.player_vel = self.player_vel.add(wind);
        }

 
        let mut next = self.player_pos.add(self.player_vel);

        // Collision horizontal: pagar dan pohon
        if self.hits_wall(next.x, self.player_pos.y)
        {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }

        // Collision vertikal: pagar dan pohon
        if self.hits_wall(next.x, next.y)
        {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }

        self.player_pos = next;


        // NPC Trainer Patrol
        let target = if self.trainer_dir.x > 0.0 {
            self.trainer_end
        } else {
            self.trainer_start
        };

        let direction = target.sub(self.trainer_pos);
        let distance = direction.norm();

        if distance <= self.trainer_speed {
            self.trainer_pos = target;

            // Balik arah ketika sampai di tujuan
            self.trainer_dir = self.trainer_dir.scale(-1.0);
        } else {
            // Normalisasi vektor arah gerak
            let unit_direction = direction.normalize();

            self.trainer_dir = unit_direction;

            // Perbarui posisi Trainer
            self.trainer_pos = self.trainer_pos.add(
                unit_direction.scale(self.trainer_speed)
            );
        }

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );
        self.render();
    }

    // Getter arah Trainer
    pub fn get_trainer_dir_x(&self) -> f32 {
        self.trainer_dir.x
    }

    pub fn get_trainer_dir_y(&self) -> f32 {
        self.trainer_dir.y
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx: usize = (px.floor() as i32).div_euclid(16).clamp(0, 19) as usize;
        let ty: usize = (py.floor() as i32).div_euclid(16).clamp(0, 13) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        let tile = self.tile_at(px, py);
        tile == 1 || tile == 4
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn draw_grass(&mut self, x: i32, y: i32) {
        self.draw_rect(x, y, 16, 16, [190, 225, 160, 255]);
        self.draw_rect(x + 3, y + 4, 1, 2, [150, 195, 120, 255]);
        self.draw_rect(x + 11, y + 11, 1, 2, [150, 195, 120, 255]);
    }
    
    fn draw_fence(&mut self, tx: usize, ty: usize) {
        let (x, y) = (tx as i32 * 16, ty as i32 * 16);
        let wood = [176, 118, 66, 255];
        let dark = [112, 70, 40, 255];
        let light = [222, 170, 105, 255];
        self.draw_grass(x, y);

        let left = tx > 0 && MAP[ty][tx - 1] == 1;
        let right = tx < 19 && MAP[ty][tx + 1] == 1;
        let up = ty > 0 && MAP[ty - 1][tx] == 1;
        let down = ty < 13 && MAP[ty + 1][tx] == 1;
        for ry in [5, 10] {
            if left {
                self.draw_rect(x, y + ry, 8, 3, wood);
            }
            if right {
                self.draw_rect(x + 8, y + ry, 8, 3, wood);
            }
        }
        if up {
            self.draw_rect(x + 6, y, 4, 8, wood);
        }
        if down {
            self.draw_rect(x + 6, y + 8, 4, 8, wood);
        }

        // Tiang pagar
        self.draw_rect(x + 5, y + 2, 6, 13, dark);
        self.draw_rect(x + 6, y + 3, 4, 11, wood);
        self.draw_rect(x + 6, y + 2, 4, 2, light);
    }

    fn draw_ice(&mut self, x: i32, y: i32) {
        self.draw_rect(x, y, 16, 16, [185, 225, 245, 255]);
        self.draw_rect(x + 3, y + 3, 5, 1, [240, 252, 255, 255]);
        self.draw_rect(x + 3, y + 4, 1, 3, [240, 252, 255, 255]);
        self.draw_rect(x + 9, y + 11, 4, 1, [140, 200, 235, 255]);
    }

    fn draw_wind(&mut self, x: i32, y: i32) {
        self.draw_rect(x, y, 16, 16, [255, 218, 145, 255]);
        let white = [255, 248, 225, 255];
        self.draw_rect(x + 2, y + 4, 9, 1, white);
        self.draw_rect(x + 9, y + 3, 1, 1, white);
        self.draw_rect(x + 5, y + 11, 9, 1, white);
        self.draw_rect(x + 12, y + 10, 1, 1, white);
    }

    fn draw_tree(&mut self, x: i32, y: i32) {
        self.draw_rect(x + 2, y + 13, 12, 3, [130, 170, 100, 255]);
        self.draw_rect(x + 6, y + 9, 4, 6, [120, 75, 40, 255]);
        self.draw_rect(x + 1, y + 3, 14, 8, [35, 120, 60, 255]);
        self.draw_rect(x + 3, y + 1, 10, 12, [45, 150, 72, 255]);
        self.draw_rect(x + 4, y + 2, 3, 2, [110, 195, 95, 255]);
        for (ax, ay) in [(3, 6), (10, 4), (8, 9)] {
            self.draw_rect(x + ax, y + ay, 3, 3, [220, 45, 50, 255]);
            self.draw_rect(x + ax, y + ay, 1, 1, [255, 190, 170, 255]);
        }
    }

    fn draw_flowers(&mut self, x: i32, y: i32, seed: usize) {
        let colors = [
            [255, 135, 175, 255],
            [255, 255, 245, 255],
            [170, 135, 245, 255],
        ];
        let color = colors[seed % colors.len()];
        for (fx, fy) in [(2, 2), (9, 6), (3, 10)] {
            self.draw_rect(x + fx + 1, y + fy, 2, 4, color);
            self.draw_rect(x + fx, y + fy + 1, 4, 2, color);
            self.draw_rect(x + fx + 1, y + fy + 1, 2, 2, [255, 205, 50, 255]);
        }
    }    

    fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 4]) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let (mut x, mut y) = (x0, y0);

        loop {
            self.draw_rect(x, y, 2, 2, color);

            if x == x1 && y == y1 {
                break;
            }

            let e2 = 2 * err;

            if e2 >= dy {
                err += dy;
                x += sx;
            }

            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..14 {
            for tx in 0..20 {
                let (x, y) = (tx as i32 * 16, ty as i32 * 16);
                match MAP[ty][tx] {
                    1 => self.draw_fence(tx, ty),
                    2 => self.draw_ice(x, y),
                    3 => self.draw_wind(x, y),
                    4 => {
                        self.draw_grass(x, y);
                        self.draw_tree(x, y);
                    }
                    5 => {
                        self.draw_grass(x, y);
                        self.draw_flowers(x, y, tx + ty);
                    }
                    _ => self.draw_grass(x, y),
                }
            }
        }

        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        // Gambar NPC Queen Chrysalis dilakukan melalui JavaScript

        // Indikator arah hadap Trainer
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }
        // Gambar Player
        /*self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );*/ /*ini dihapus*/

        // Visualisasi vektor kecepatan Player
        if self.player_vel.norm() > 0.05 {
            let x0 = self.player_pos.x as i32 + 8;
            let y0 = self.player_pos.y as i32 + 8;
            let x1 = x0 + (self.player_vel.x * 12.0) as i32;
            let y1 = y0 + (self.player_vel.y * 12.0) as i32;

            self.draw_line(x0, y0, x1, y1, [255, 235, 120, 255]);
        }
    }
}
