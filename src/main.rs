mod block;
mod chunk;
mod render;

use block::{BlockRegistry, AIR};
use chunk::Chunk;

fn main() {
    let mut reg = BlockRegistry::new();
    let stone = reg.register("stone", true);
    let dirt = reg.register("dirt", true);
    let grass = reg.register("grass", true);
    let ruby = reg.register("ruby", true);

    let mut chunk = Chunk::new();
    for x in 0..16 {
        for z in 0..16 {
            chunk.set(x, 0, z, stone);
            chunk.set(x, 1, z, dirt);
            chunk.set(x, 2, z, grass);
        }
    }
    chunk.set(7, 2, 7, ruby);
    chunk.set(5, 2, 5, AIR);

    render::write_html(&chunk, &reg, "javahorizon.html").expect("lỗi ghi html");
    println!("Đã tạo javahorizon.html");
}
