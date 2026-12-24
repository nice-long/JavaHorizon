use std::collections::HashMap;

pub type BlockId = u16;

pub const AIR: BlockId = 0;

#[derive(Debug, Clone)]
pub struct BlockDef {
    pub id: BlockId,
    pub name: String,
    pub solid: bool,
}

pub struct BlockRegistry {
    defs: Vec<BlockDef>,
    by_name: HashMap<String, BlockId>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        let mut reg = BlockRegistry {
            defs: Vec::new(),
            by_name: HashMap::new(),
        };
        // Id 0 luôn là air
        reg.register("air", false);
        reg
    }

    /// Đăng ký block mới. Nếu tên đã tồn tại thì trả về id cũ.
    pub fn register(&mut self, name: &str, solid: bool) -> BlockId {
        if let Some(&id) = self.by_name.get(name) {
            return id;
        }
        let id = self.defs.len() as BlockId;
        self.defs.push(BlockDef {
            id,
            name: name.to_string(),
            solid,
        });
        self.by_name.insert(name.to_string(), id);
        id
    }

    pub fn get(&self, id: BlockId) -> Option<&BlockDef> {
        self.defs.get(id as usize)
    }

    pub fn id_of(&self, name: &str) -> Option<BlockId> {
        self.by_name.get(name).copied()
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }
}
