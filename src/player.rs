//! Vật lý người chơi, tính theo từng tick (20 tick = 1 giây).
use crate::block::BlockRegistry;
use crate::level::Level;

pub const WIDTH: f64 = 0.6;
pub const HEIGHT: f64 = 1.8;
const GRAVITY: f64 = 0.08;
const DRAG: f64 = 0.98;
const JUMP: f64 = 0.42;
const WALK: f64 = 4.317 / 20.0;
const EPS: f64 = 1e-7;
const MIN_Y: f64 = -64.0;
const SPAWN: [f64; 3] = [0.0, 80.0, 0.0];

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub dx: f64,
    pub dz: f64,
    pub jump: bool,
}

pub struct Player {
    /// Vị trí chân, ở giữa thân.
    pub pos: [f64; 3],
    pub vel_y: f64,
    pub on_ground: bool,
}

impl Player {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Player { pos: [x, y, z], vel_y: 0.0, on_ground: false }
    }

    pub fn tick(&mut self, input: Input, level: &Level, reg: &BlockRegistry) {
        let len = input.dx.hypot(input.dz).max(1.0);
        if input.jump && self.on_ground {
            self.vel_y = JUMP;
        }
        // Đi trục y trước, rồi tới x và z
        let vy = self.vel_y;
        let hit_y = self.move_axis(1, vy, level, reg);
        self.on_ground = hit_y && vy < 0.0;
        self.move_axis(0, input.dx / len * WALK, level, reg);
        self.move_axis(2, input.dz / len * WALK, level, reg);
        if hit_y {
            self.vel_y = 0.0;
        }
        self.vel_y = (self.vel_y - GRAVITY) * DRAG;
        if self.pos[1] < MIN_Y { self.pos = SPAWN; self.vel_y = 0.0; self.on_ground = false; }
    }

    /// Di chuyển trên một trục. Trả về true nếu đụng block rắn.
    fn move_axis(&mut self, axis: usize, delta: f64, level: &Level, reg: &BlockRegistry) -> bool {
        let steps = (delta.abs() / 0.9).ceil().max(1.0);
        let step = delta / steps;
        for _ in 0..steps as u32 {
            self.pos[axis] += step;
            if !self.collides(level, reg) {
                continue;
            }
            // Đẩy người chơi về sát mặt block vừa đụng
            let (lo, hi) = self.bounds(axis);
            self.pos[axis] += if step > 0.0 {
                (hi - EPS).floor() - hi
            } else {
                (lo + EPS).floor() + 1.0 - lo
            };
            return true;
        }
        false
    }

    fn bounds(&self, axis: usize) -> (f64, f64) {
        let p = self.pos[axis];
        if axis == 1 { (p, p + HEIGHT) } else { (p - WIDTH / 2.0, p + WIDTH / 2.0) }
    }

    /// Người chơi có đè lên ô này không.
    pub fn overlaps(&self, cell: [i32; 3]) -> bool {
        (0..3).all(|a| {
            let (lo, hi) = self.bounds(a);
            lo + EPS < cell[a] as f64 + 1.0 && hi - EPS > cell[a] as f64
        })
    }

    fn collides(&self, level: &Level, reg: &BlockRegistry) -> bool {
        let range = |a| {
            let (lo, hi) = self.bounds(a);
            (lo + EPS).floor() as i32..=(hi - EPS).floor() as i32
        };
        range(0).any(|x| {
            range(1).any(|y| range(2).any(|z| reg.get(level.get(x, y, z)).is_some_and(|d| d.solid)))
        })
    }
}
