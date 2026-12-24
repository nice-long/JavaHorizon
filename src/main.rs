mod assets;
mod atlas;

const PACK: &str = "pack.zip";

fn main() {
    let names = match assets::list_block_textures(PACK) {
        Ok(n) => n,
        Err(e) => {
            println!("Lỗi mở zip: {}", e);
            return;
        }
    };

    match atlas::build(PACK, &names) {
        Ok((img, placed)) => {
            img.save("atlas.png").expect("lỗi lưu atlas.png");
            println!("Số tile đã ghép: {}", placed.len());
            println!("Kích thước ảnh: {}x{}", img.width(), img.height());
            println!("Đã lưu atlas.png");
        }
        Err(e) => println!("Lỗi ghép atlas: {}", e),
    }
}
