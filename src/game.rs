//! Trạng thái game và vòng tick.
use crate::block::{BlockId, BlockRegistry, AIR};
use crate::inventory::Inventory;
use crate::level::Level;
use crate::player::{Input, Player};

pub const DAY_TICKS: u64 = 24_000;

pub struct Game {
    pub reg: BlockRegistry,
    pub level: Level,
    pub player: Player,
    pub inv: Inventory,
    pub tick: u64,
}

impl Game {
    pub fn new() -> Self {
        let mut reg = BlockRegistry::new();
        let stone = reg.register("stone", true);
        let dirt = reg.register("dirt", true);
        let grass = reg.register("grass", true);
        let mut level = Level::default();
        level.generate(32, stone, dirt, grass);
        Game { reg, level, player: Player::new(0.5, 20.0, 0.5), inv: Inventory::new(), tick: 0 }
    }

    pub fn step(&mut self, input: Input) {
        self.level.ensure_around(self.player.pos[0], self.player.pos[2], 48); self.player.tick(input, &self.level, &self.reg);
        self.tick += 1;
    }

    pub fn time_of_day(&self) -> u64 {
        self.tick % DAY_TICKS
    }

    /// Phá block và nhặt vào túi đồ.
    pub fn break_block(&mut self, [x, y, z]: [i32; 3]) -> Option<BlockId> {
        let id = self.level.get(x, y, z);
        if id == AIR {
            return None;
        }
        self.level.set(x, y, z, AIR);
        self.inv.add(id, 1);
        Some(id)
    }

    /// Đặt block lấy từ túi đồ.
    pub fn place_block(&mut self, cell @ [x, y, z]: [i32; 3], id: BlockId) -> bool {
        if id == AIR || self.level.get(x, y, z) != AIR || self.player.overlaps(cell) {
            return false;
        }
        if !self.inv.remove(id, 1) {
            return false;
        }
        self.level.set(x, y, z, id);
        true
    }
}
