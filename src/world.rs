use std::fs;

use crate::chunk::Chunk;

pub fn save_chunk(path: &str, chunk: &Chunk) -> std::io::Result<()> {
    fs::write(path, chunk.to_bytes())
}

pub fn load_chunk(path: &str) -> Option<Chunk> {
    let data = fs::read(path).ok()?;
    Chunk::from_bytes(&data)
}
