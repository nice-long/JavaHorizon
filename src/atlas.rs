use image::{GenericImage, RgbaImage};

use crate::assets;

pub const TILE: u32 = 16;
pub const COLS: u32 = 16;
const MAX_TILES: usize = (COLS * COLS) as usize;

/// Ghép các texture 16x16 đầu tiên thành một ảnh lưới.
/// Trả về ảnh và danh sách tên texture đã được ghép (theo thứ tự ô).
pub fn build(pack: &str, names: &[String]) -> Result<(RgbaImage, Vec<String>), String> {
    let mut tiles: Vec<(String, RgbaImage)> = Vec::new();

    for name in names {
        if tiles.len() == MAX_TILES {
            break;
        }
        let bytes = assets::read_entry(pack, name).map_err(|e| e.to_string())?;
        let img = image::load_from_memory(&bytes)
            .map_err(|e| e.to_string())?
            .to_rgba8();
        // Bỏ qua texture không phải 16x16 (ví dụ 32x32 hoặc ảnh animation)
        if img.width() == TILE && img.height() == TILE {
            tiles.push((name.clone(), img));
        }
    }

    let rows = (tiles.len() as u32).div_ceil(COLS).max(1);
    let mut atlas = RgbaImage::new(COLS * TILE, rows * TILE);
    let mut placed = Vec::new();

    for (i, (name, img)) in tiles.iter().enumerate() {
        let x = (i as u32 % COLS) * TILE;
        let y = (i as u32 / COLS) * TILE;
        atlas.copy_from(img, x, y).map_err(|e| e.to_string())?;
        placed.push(name.clone());
    }

    Ok((atlas, placed))
}
