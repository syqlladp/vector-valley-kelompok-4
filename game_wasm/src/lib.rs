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

fn maze_map() -> Vec<Vec<u8>> {
    MAP.iter().map(|row| row.to_vec()).collect()
}

const VILLAGE: [&str; 28] = [
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "T............................P..IP.I.PIP",
    "T.T.T.GG..T.TBBB.........T..I.PI22P..IPP",
    "T.....==......B..f...BBB..TP..I.==.PI..P",
    "T.T.T.==.fTfT.........B.....PI..==.IP.IP",
    "T.....==.......f........f...IP.I==I..P.P",
    "T.T.T.==..T.T....T.........I..P.==P.I.PP",
    "T.....==......HHH......HHH.P.I.P==.P..IP",
    "T.....==......HHH......HHH......==.....T",
    "T.BBB.==....f.HHH.S....HHH..f...==..T..T",
    "T..B..==........................==.....T",
    "T...f.============================..f..T",
    "T.....============================.....T",
    "T.###..............==.............T....T",
    "T.........HHH..HHH.==.HHH..HHH.........T",
    "T....T....HHH..HHH.==.HHH..HHH....BBB..T",
    "T..BBB....HHH..HHH.==.HHf..HHH.f...B...T",
    "T...B.........f....==................f.T",
    "T.......========================.......T",
    "T..f.T..========================...###.T",
    "T..................==..................T",
    "T~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~~~~~~~T",
    "T~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~~~~~~~T",
    "T.......T..........==.........T........T",
    "T.BBB.....#####....==....#####...BBB...T",
    "T..B...f.........f.==.f........f..B....T",
    "T......................................T",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
];

const HOUSES: [(i32, i32); 6] = [(14, 7), (23, 7), (10, 14), (27, 14), (15, 14), (22, 14)];

fn village_map() -> Vec<Vec<u8>> {
    VILLAGE.iter().map(|row| row.chars().map(|c| match c {
        '#' => 1, 'I' => 2, 'T' => 4, 'f' => 5, 'H' => 6, 'S' => 7,
        '2' => 8, 'G' => 9, '~' => 10, '=' => 11, 'B' => 12, 'P' => 13,
        _ => 0,
    }).collect()).collect()
}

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
    apples: Vec<(usize, usize)>,
    map: Vec<Vec<u8>>,
    cam_x: i32,
    cam_y: i32,
    in_village: bool,
    tick: u32,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(-100.0, -100.0),
            trainer_dir: Vec2::new(1.0, 0.0),
            trainer_start: Vec2::new(96.0, 112.0),
            trainer_end: Vec2::new(224.0, 112.0),
            trainer_speed: 1.0,
            spotted: false,
            input_mask: 0,
            apples: vec![],
            map: village_map(),
            cam_x: 0,
            cam_y: 0,
            in_village: true,
            tick: 0,
        };

        if engine.hits_wall(pos_x, pos_y){
            engine.player_pos = Vec2::new(312.0, 272.0);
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

    pub fn get_cam_x(&self) -> i32 {
    self.cam_x
    }

    pub fn get_cam_y(&self) -> i32 {
        self.cam_y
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
        self.tick = self.tick.wrapping_add(1);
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

        let px = ((self.player_pos.x + 8.0) / 16.0) as usize;
        let py = ((self.player_pos.y + 8.0) / 16.0) as usize;
        self.apples.retain(|&apple| apple != (px, py));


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
        // Pindah antara desa dan maze
        if self.in_village {
            if self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0) == 9 {
                self.enter_maze();
            }
        } else if self.apples.is_empty() && px == 10 && py == 12 {
            self.enter_village();
        }

            if self.in_village {
            self.trainer_pos = Vec2::new(-100.0, -100.0);
            self.spotted = false;
        }
        self.render();
    }

    fn enter_maze(&mut self) {
        self.in_village = false;
        self.map = maze_map();
        self.player_pos = Vec2::new(32.0, 16.0);
        self.player_vel = Vec2::new(0.0, 0.0);
        self.apples = vec![(8, 1), (18, 3), (2, 5), (10, 9), (18, 11)];
        self.trainer_pos = Vec2::new(96.0, 112.0);
        self.trainer_dir = Vec2::new(1.0, 0.0);
    }

    fn enter_village(&mut self) {
        self.in_village = true;
        self.map = village_map();
        self.player_pos = Vec2::new(96.0, 48.0);
        self.player_vel = Vec2::new(0.0, 0.0);
        self.apples.clear();
    }

    // Getter arah Trainer
    pub fn get_trainer_dir_x(&self) -> f32 {
        self.trainer_dir.x
    }

    pub fn get_trainer_dir_y(&self) -> f32 {
        self.trainer_dir.y
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx: usize = (px.floor() as i32).div_euclid(16).clamp(0, self.map[0].len() as i32 - 1) as usize;
        let ty: usize = (py.floor() as i32).div_euclid(16).clamp(0, self.map.len() as i32 - 1) as usize;
        self.map[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        let tile = self.tile_at(px, py);
        matches!(tile, 1 | 4 | 6 | 7 | 10 | 12 | 13)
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
                let (px, py) = (x + dx - self.cam_x, y + dy - self.cam_y);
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

        let left = tx > 0 && self.map[ty][tx - 1] == 1;
        let right = tx + 1 < self.map[0].len() && self.map[ty][tx + 1] == 1;
        let up = ty > 0 && self.map[ty - 1][tx] == 1;
        let down = ty + 1 < self.map.len() && self.map[ty + 1][tx] == 1;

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

    fn draw_water(&mut self, x: i32, y: i32) {
        let s = (self.tick / 10 % 8) as i32;
        self.draw_rect(x, y, 16, 16, [90, 170, 220, 255]);
        self.draw_rect(x + 1 + s, y + 4, 6, 1, [180, 225, 250, 255]);
        self.draw_rect(x + 9 - s, y + 11, 6, 1, [180, 225, 250, 255]);
    }

    fn draw_path(&mut self, x: i32, y: i32) {
        self.draw_rect(x, y, 16, 16, [95, 110, 165, 255]);
        for (sx, sy, w, h) in [(0, 0, 7, 5), (8, 0, 8, 4), (0, 6, 4, 5), (5, 6, 7, 4), (13, 5, 3, 6), (0, 12, 8, 4), (9, 11, 6, 5)] {
            self.draw_rect(x + sx, y + sy, w, h, [140, 160, 215, 255]);
            self.draw_rect(x + sx + 1, y + sy, w - 2, 1, [180, 198, 240, 255]);
        }
    }

    fn draw_pine(&mut self, x: i32, y: i32) {
        self.draw_rect(x, y, 16, 16, [225, 240, 250, 255]);
        self.draw_rect(x + 7, y + 12, 2, 4, [110, 75, 50, 255]);
        self.draw_rect(x + 6, y + 2, 4, 4, [45, 110, 100, 255]);
        self.draw_rect(x + 4, y + 6, 8, 3, [45, 110, 100, 255]);
        self.draw_rect(x + 2, y + 9, 12, 3, [35, 90, 85, 255]);
        self.draw_rect(x + 6, y + 1, 4, 2, [255, 255, 255, 255]);
    }

    fn draw_well(&mut self, x: i32, y: i32) {
        self.draw_rect(x + 2, y + 1, 12, 3, [150, 80, 45, 255]);
        self.draw_rect(x + 3, y + 4, 2, 6, [112, 70, 40, 255]);
        self.draw_rect(x + 11, y + 4, 2, 6, [112, 70, 40, 255]);
        self.draw_rect(x + 2, y + 9, 12, 6, [150, 150, 160, 255]);
        self.draw_rect(x + 4, y + 9, 8, 2, [70, 130, 200, 255]);
    }

    fn draw_gate(&mut self, x: i32, y: i32) {
        self.draw_rect(x, y, 16, 16, [112, 70, 40, 255]);
        self.draw_rect(x + 2, y + 4, 12, 12, [50, 35, 25, 255]);
        self.draw_rect(x + 6, y + 1, 4, 3, [220, 45, 50, 255]);
    }

    fn draw_hill(&mut self, x: i32, y: i32) {
        self.draw_grass(x, y);
        self.draw_rect(x + 2, y + 13, 12, 2, [130, 170, 100, 255]);
        self.draw_rect(x + 3, y + 2, 10, 12, [50, 115, 65, 255]);
        self.draw_rect(x + 1, y + 4, 14, 8, [50, 115, 65, 255]);
        self.draw_rect(x + 4, y + 3, 5, 2, [90, 160, 80, 255]);
        for (fx, fy) in [(3, 6), (8, 4), (11, 8), (6, 10)] {
            self.draw_rect(x + fx, y + fy, 3, 3, [240, 140, 200, 255]);
            self.draw_rect(x + fx + 1, y + fy + 1, 1, 1, [255, 240, 150, 255]);
        }
    }

    fn draw_house(&mut self, x: i32, y: i32, roof: [u8; 4]) {
        let shade = [roof[0] / 2 + 30, roof[1] / 2 + 20, roof[2] / 2 + 10, 255];
        for row in 0..5 {
            let (ry, inset) = (y + row * 4, (4 - row) * 3);
            self.draw_rect(x + inset, ry, 48 - inset * 2, 4, roof);
            self.draw_rect(x + inset, ry + 3, 48 - inset * 2, 1, shade);
            let mut gx = x + inset + 2 + (row % 2) * 3;
            while gx < x + 48 - inset {
                self.draw_rect(gx, ry, 1, 3, shade);
                gx += 6;
            }
        }
        self.draw_rect(x + 2, y + 20, 44, 28, [215, 135, 120, 255]);
        for row in 0..7 {
            let by = y + 20 + row * 4;
            self.draw_rect(x + 2, by + 3, 44, 1, [170, 95, 90, 255]);
            let mut bx = x + 5 + (row % 2) * 4;
            while bx < x + 45 {
                self.draw_rect(bx, by, 1, 3, [170, 95, 90, 255]);
                bx += 8;
            }
        }
        self.draw_rect(x + 19, y + 31, 10, 17, [90, 45, 35, 255]);
        self.draw_rect(x + 26, y + 39, 2, 2, [245, 200, 80, 255]);
        for wx in [5, 33] {
            self.draw_rect(x + wx, y + 27, 10, 11, [90, 45, 35, 255]);
            self.draw_rect(x + wx + 2, y + 29, 2, 7, [255, 225, 140, 255]);
            self.draw_rect(x + wx + 6, y + 29, 2, 7, [255, 225, 140, 255]);
            self.draw_rect(x + wx, y + 38, 10, 3, [60, 130, 65, 255]);
            for f in [1, 4, 7] {
                self.draw_rect(x + wx + f, y + 37, 2, 2, [240, 130, 200, 255]);
            }
        }
    }

    fn draw_smoke(&mut self, x: i32, y: i32) {
        self.draw_rect(x + 33, y + 1, 6, 10, [120, 80, 70, 255]);
        self.draw_rect(x + 32, y, 8, 2, [90, 55, 50, 255]);
        for i in 0..3 {
            let t = ((self.tick / 4 + i * 8) % 24) as i32;
            let size = 3 + t / 8;
            self.draw_rect(x + 34 + t / 6, y - 3 - t, size, size, [240, 240, 240, 255]);
        }
    }

    fn draw_lamp(&mut self, x: i32, y: i32) {
        let glow = if self.tick / 20 % 2 == 0 { [255, 235, 130, 255] } else { [255, 250, 200, 255] };
        self.draw_rect(x + 7, y + 6, 2, 9, [70, 65, 90, 255]);
        self.draw_rect(x + 5, y + 14, 6, 2, [70, 65, 90, 255]);
        self.draw_rect(x + 5, y + 1, 6, 6, [70, 65, 90, 255]);
        self.draw_rect(x + 6, y + 2, 4, 4, glow);
    }

    fn draw_butterfly(&mut self, x: i32, y: i32, color: [u8; 4]) {
        let t = self.tick as i32;
        let bx = x + ((t / 2 % 48) - 24).abs();
        let by = y + ((t / 3 % 20) - 10).abs();
        let wing = if t / 6 % 2 == 0 { 3 } else { 1 };
        self.draw_rect(bx - wing, by, wing, 3, color);
        self.draw_rect(bx + 1, by, wing, 3, color);
        self.draw_rect(bx, by, 1, 4, [60, 40, 30, 255]);
    }

    fn draw_chicken(&mut self, x: i32, y: i32) {
        let v = (self.tick / 3 % 80) as i32;
        let cx = x + 40 - (v - 40).abs();
        let right = v < 40;
        let hop = (self.tick / 8 % 2) as i32;
        let head = if right { cx + 7 } else { cx - 1 };
        self.draw_rect(cx, y + 6 - hop, 10, 6, [255, 250, 235, 255]);
        self.draw_rect(head, y + 2 - hop, 4, 5, [255, 250, 235, 255]);
        self.draw_rect(head + 1, y + 1 - hop, 2, 2, [220, 50, 50, 255]);
        self.draw_rect(if right { head + 4 } else { head - 2 }, y + 4 - hop, 2, 2, [240, 160, 40, 255]);
        self.draw_rect(if right { head + 2 } else { head + 1 }, y + 3 - hop, 1, 1, [40, 30, 30, 255]);
        self.draw_rect(cx + 3, y + 12 - hop, 1, 2, [240, 160, 40, 255]);
        self.draw_rect(cx + 7, y + 12 - hop, 1, 2, [240, 160, 40, 255]);
    }

    fn draw_life(&mut self) {
        for (x, y) in [(224, 160), (416, 160), (272, 320), (352, 320)] {
            self.draw_lamp(x, y);
        }
        for (x, y) in HOUSES {
            self.draw_smoke(x * 16, y * 16);
        }
        self.draw_chicken(190, 166);
        self.draw_chicken(360, 322);
        self.draw_butterfly(230, 190, [255, 140, 190, 255]);
        self.draw_butterfly(390, 200, [255, 220, 70, 255]);
        self.draw_butterfly(200, 330, [160, 130, 245, 255]);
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
        let map_w = self.map[0].len() as i32 * 16;
        let map_h = self.map.len() as i32 * 16;
        self.cam_x = (self.player_pos.x as i32 + 8 - WIDTH as i32 / 2).clamp(0, map_w - WIDTH as i32);
        self.cam_y = (self.player_pos.y as i32 + 8 - HEIGHT as i32 / 2).clamp(0, map_h - HEIGHT as i32);

        for ty in 0..self.map.len() {
            for tx in 0..self.map[0].len() {
                let (x, y) = (tx as i32 * 16, ty as i32 * 16);
                match self.map[ty][tx] {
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
                    7 => {
                        self.draw_grass(x, y);
                        self.draw_well(x, y);
                    }
                    8 => {
                        self.draw_gate(x, y);
                        self.draw_rect(x + 5, y + 8, 6, 5, [240, 200, 60, 255]);
                        self.draw_rect(x + 6, y + 5, 4, 3, [170, 170, 180, 255]);
                    }
                    9 => self.draw_gate(x, y),
                    10 => self.draw_water(x, y),
                    11 => self.draw_path(x, y),
                    12 => self.draw_hill(x, y),
                    13 => self.draw_pine(x, y),
                    _ => self.draw_grass(x, y),
                }
            }
        }

        if self.in_village {
            for (i, (hx, hy)) in HOUSES.iter().enumerate() {
                let roof = if i % 2 == 0 { [190, 70, 55, 255] } else { [70, 110, 160, 255] };
                self.draw_house(hx * 16, hy * 16, roof);
            }
        }

        if self.in_village {
            self.draw_life();
        } else {
            self.draw_butterfly(60, 110, [255, 140, 190, 255]);
            self.draw_butterfly(220, 110, [255, 220, 70, 255]);
        }

        for (ax, ay) in self.apples.clone() {
        let (x, y) = (ax as i32 * 16, ay as i32 * 16);
        self.draw_rect(x + 4, y + 5, 8, 8, [220, 40, 45, 255]);
        self.draw_rect(x + 7, y + 2, 2, 4, [110, 70, 35, 255]);
        self.draw_rect(x + 9, y + 3, 3, 2, [60, 160, 70, 255]);
        self.draw_rect(x + 5, y + 6, 2, 2, [255, 180, 170, 255]);
    }

        // Pintu keluar muncul kalau semua apel sudah diambil
        if !self.in_village && self.apples.is_empty() {
            self.draw_rect(160, 192, 16, 16, [255, 215, 60, 255]);
            self.draw_rect(163, 195, 10, 13, [120, 75, 40, 255]);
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
