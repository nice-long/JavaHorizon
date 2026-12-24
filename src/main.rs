mod block;
mod chunk;
mod mods;
mod world;

use std::thread::sleep;
use std::time::Duration;

use block::{BlockRegistry, AIR};
use chunk::Chunk;
use mods::ModHost;

const SAVE_PATH: &str = "world_0_0.chunk";
const TICKS: i64 = 100;

fn main() {
    let mut reg = BlockRegistry::new();
    let stone = reg.register("stone", true);
    let dirt = reg.register("dirt", true);
    let grass = reg.register("grass", true);

    let host = ModHost::load("mods").expect("lỗi nạp mod");
    host.call_on_load().expect("lỗi on_load");
    for name in host.pending_blocks.borrow().iter() {
        reg.register(name, true);
    }
    let ruby = reg.id_of("ruby").expect("chưa có ruby");

    // Tải chunk nếu đã lưu trước đó, nếu chưa thì tạo mới
    let mut chunk = match world::load_chunk(SAVE_PATH) {
        Some(c) => {
            println!("Đã tải chunk từ {}", SAVE_PATH);
            c
        }
        None => {
            println!("Tạo chunk mới");
            let mut c = Chunk::new();
            for x in 0..16 {
                for z in 0..16 {
                    c.set(x, 0, z, stone);
                    c.set(x, 1, z, dirt);
                    c.set(x, 2, z, grass);
                }
            }
            c.set(7, 2, 7, ruby);
            host.call_on_place(7, 2, 7, "ruby").expect("lỗi on_place");
            c
        }
    };

    // Phá grass ở (5, 2, 5) nếu nó còn tồn tại
    if chunk.get(5, 2, 5) == Some(grass) {
        chunk.set(5, 2, 5, AIR);
        host.call_on_break(5, 2, 5, "grass").expect("lỗi on_break");
    }

    // Vòng lặp tick: 20 tick mỗi giây
    for tick in 0..TICKS {
        host.call_on_tick(tick).expect("lỗi on_tick");
        sleep(Duration::from_millis(50));
    }

    world::save_chunk(SAVE_PATH, &chunk).expect("lỗi lưu chunk");
    println!("Đã lưu chunk vào {}", SAVE_PATH);

    let name_at = |x, y, z| {
        chunk
            .get(x, y, z)
            .and_then(|id| reg.get(id))
            .map(|d| d.name.clone())
    };

    println!("Block tại (5, 2, 5): {:?}", name_at(5, 2, 5));
    println!("Block tại (7, 2, 7): {:?}", name_at(7, 2, 7));
    println!("Block tại (0, 0, 0): {:?}", name_at(0, 0, 0));
}
