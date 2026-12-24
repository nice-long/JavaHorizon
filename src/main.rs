mod block;
mod inventory;

use block::BlockRegistry;
use inventory::{craft, Inventory, Recipe};

fn main() {
    let mut reg = BlockRegistry::new();
    let stone = reg.register("stone", true);
    let ruby = reg.register("ruby", true);

    let mut inv = Inventory::new();
    inv.add(stone, 10);

    // Công thức: 4 stone -> 1 ruby
    let recipe = Recipe {
        input: vec![(stone, 4)],
        output: (ruby, 1),
    };

    for i in 1..=3 {
        let ok = craft(&mut inv, &recipe);
        println!(
            "Lần {}: craft {} | stone còn {} | ruby {}",
            i,
            ok,
            inv.count(stone),
            inv.count(ruby)
        );
    }
}
