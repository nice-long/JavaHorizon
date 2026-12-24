//! Thế giới nhiều chunk (mỗi chunk 16x16x16), tọa độ được phép âm.
use std::collections::HashMap;

use crate::block::{BlockId, AIR};
use crate::chunk::{Chunk, CHUNK_SIZE};

const S: i32 = CHUNK_SIZE as i32;

#[derive(Default)]
pub struct Level {
    chunks: HashMap<(i32, i32, i32), Chunk>,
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

    /// Sinh địa hình đồi thoải cho vùng [-r, r) theo x và z.
    pub fn generate(&mut self, r: i32, stone: BlockId, dirt: BlockId, grass: BlockId) {
        for x in -r..r {
            for z in -r..r {
                let h = 6 + ((x as f64 / 9.0).sin() * 2.0 + (z as f64 / 7.0).cos() * 2.0).round() as i32;
                for y in 0..=h {
                    let id = if y == h { grass } else if y >= h - 3 { dirt } else { stone };
                    self.set(x, y, z, id);
                }
            }
        }
    }
}
