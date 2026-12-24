//! Thế giới nhiều chunk (mỗi chunk 16x16x16), tọa độ được phép âm.
use std::collections::{HashMap, HashSet};
use crate::block::{BlockId, AIR};
use crate::chunk::{Chunk, CHUNK_SIZE};

const S: i32 = CHUNK_SIZE as i32;

#[derive(Default)]
pub struct Level {
    chunks: HashMap<(i32, i32, i32), Chunk>,
    /// Các cột chunk (cx, cz) đã sinh địa hình.
    columns: HashSet<(i32, i32)>,
    /// Block dùng để sinh địa hình, giữ lại để sinh thêm khi người chơi đi xa.
    ids: Option<(BlockId, BlockId, BlockId)>,
}

/// Chiều cao mặt đất tại (x, z).
fn height(x: i32, z: i32) -> i32 {
    6 + ((x as f64 / 9.0).sin() * 2.0 + (z as f64 / 7.0).cos() * 2.0).round() as i32
}

impl Level {
    fn split(x: i32, y: i32, z: i32) -> ((i32, i32, i32), (usize, usize, usize)) {
        (
            (x.div_euclid(S), y.div_euclid(S), z.div_euclid(S)),
            (x.rem_euclid(S) as usize, y.rem_euclid(S) as usize, z.rem_euclid(S) as usize),
        )
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> BlockId {
        let (c, (lx, ly, lz)) = Self::split(x, y, z);
        self.chunks.get(&c).and_then(|ch| ch.get(lx, ly, lz)).unwrap_or(AIR)
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, id: BlockId) {
        let (c, (lx, ly, lz)) = Self::split(x, y, z);
        self.chunks.entry(c).or_insert_with(Chunk::new).set(lx, ly, lz, id);
    }

    /// Sinh địa hình quanh gốc, vùng khoảng [-r, r).
    pub fn generate(&mut self, r: i32, stone: BlockId, dirt: BlockId, grass: BlockId) {
        self.ids = Some((stone, dirt, grass));
        self.ensure_around(0.0, 0.0, r);
    }

    /// Sinh thêm địa hình trong bán kính r (block) quanh (px, pz).
    /// Gọi trước mỗi tick để chunk dưới chân người chơi luôn có sẵn.
    pub fn ensure_around(&mut self, px: f64, pz: f64, r: i32) {
        let (x0, z0) = (px.floor() as i32, pz.floor() as i32);
        for cx in (x0 - r).div_euclid(S)..=(x0 + r).div_euclid(S) {
            for cz in (z0 - r).div_euclid(S)..=(z0 + r).div_euclid(S) {
                self.gen_column(cx, cz);
            }
        }
    }

    fn gen_column(&mut self, cx: i32, cz: i32) {
        let Some((stone, dirt, grass)) = self.ids else { return };
        if !self.columns.insert((cx, cz)) {
            return;
        }
        for lx in 0..S {
            for lz in 0..S {
                let (x, z) = (cx * S + lx, cz * S + lz);
                let h = height(x, z);
                for y in 0..=h {
                    let id = if y == h { grass } else if y >= h - 3 { dirt } else { stone };
                    self.set(x, y, z, id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_far_from_origin() {
        let mut l = Level::default();
        l.generate(32, 1, 2, 3);
        l.ensure_around(300.0, -200.0, 48);
        assert_ne!(l.get(300, 3, -200), AIR);
    }
}
