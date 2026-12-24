use std::fs::File;
use std::io::Read;

use zip::result::ZipResult;
use zip::ZipArchive;

/// Liệt kê các file texture block (.png) trong resource pack.
pub fn list_block_textures(path: &str) -> ZipResult<Vec<String>> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut names = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        if name.contains("assets/minecraft/textures/block/") && name.ends_with(".png") {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Đọc nội dung một file bên trong zip.
pub fn read_entry(path: &str, entry: &str) -> ZipResult<Vec<u8>> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut f = archive.by_name(entry)?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    Ok(buf)
}
