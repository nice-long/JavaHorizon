use std::collections::HashMap;

use crate::block::BlockId;

pub struct Inventory {
    items: HashMap<BlockId, u32>,
}

impl Inventory {
    pub fn new() -> Self {
        Inventory { items: HashMap::new() }
    }

    pub fn add(&mut self, id: BlockId, n: u32) {
        *self.items.entry(id).or_insert(0) += n;
    }

    pub fn count(&self, id: BlockId) -> u32 {
        self.items.get(&id).copied().unwrap_or(0)
    }

    /// Bỏ n vật phẩm. Trả về false nếu không đủ, và không bỏ gì cả.
    pub fn remove(&mut self, id: BlockId, n: u32) -> bool {
        let have = self.count(id);
        if have < n {
            return false;
        }
        if have == n {
            self.items.remove(&id);
        } else {
            self.items.insert(id, have - n);
        }
        true
    }
}

/// Công thức: cần đủ các nguyên liệu trong `input`, đổi ra `output`.
pub struct Recipe {
    pub input: Vec<(BlockId, u32)>,
    pub output: (BlockId, u32),
}

/// Thử chế tạo. Trả về false nếu thiếu nguyên liệu, và giữ nguyên inventory.
pub fn craft(inv: &mut Inventory, recipe: &Recipe) -> bool {
    if recipe.input.iter().any(|&(id, n)| inv.count(id) < n) {
        return false;
    }
    for &(id, n) in &recipe.input {
        inv.remove(id, n);
    }
    inv.add(recipe.output.0, recipe.output.1);
    true
}
