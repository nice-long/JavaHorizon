use crate::block::{BlockId, AIR};

pub const CHUNK_SIZE: usize = 16;
const VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

pub struct Chunk {
    blocks: Vec<BlockId>,
}

impl Chunk {
    pub fn new() -> Self {
        Chunk {
            blocks: vec![AIR; VOLUME],
        }
    }

    /// Chuyển tọa độ (x, y, z) thành chỉ số mảng. Trả về None nếu nằm ngoài chunk.
    fn index(x: usize, y: usize, z: usize) -> Option<usize> {
        if x < CHUNK_SIZE && y < CHUNK_SIZE && z < CHUNK_SIZE {
            Some(x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE)
        } else {
            None
        }
    }

    pub fn get(&self, x: usize, y: usize, z: usize) -> Option<BlockId> {
        Self::index(x, y, z).map(|i| self.blocks[i])
    }

    /// Đặt block. Trả về false nếu tọa độ nằm ngoài chunk.
    pub fn set(&mut self, x: usize, y: usize, z: usize, id: BlockId) -> bool {
        match Self::index(x, y, z) {
            Some(i) => {
                self.blocks[i] = id;
                true
            }
            None => false,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.blocks.iter().flat_map(|id| id.to_le_bytes()).collect()
    }

    pub fn from_bytes(data: &[u8]) -> Option<Chunk> {
        if data.len() != VOLUME * 2 {
            return None;
        }
        let blocks = data
            .chunks(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect();
        Some(Chunk { blocks })
    }
}
