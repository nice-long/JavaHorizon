use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

use mlua::{Function, Lua, Result};

pub struct ModHost {
    lua: Lua,
    pub pending_blocks: Rc<RefCell<Vec<String>>>,
}

impl ModHost {
    /// Nạp tất cả file .lua trong thư mục `dir`.
    pub fn load(dir: &str) -> Result<Self> {
        let lua = Lua::new();
        let pending: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));

        let p = pending.clone();
        let reg_fn = lua.create_function(move |_, name: String| {
            p.borrow_mut().push(name);
            Ok(())
        })?;
        lua.globals().set("register_block", reg_fn)?;

        if let Ok(entries) = fs::read_dir(dir) {
            let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            paths.sort();
            for path in paths {
                if path.extension().and_then(|s| s.to_str()) == Some("lua") {
                    let code = fs::read_to_string(&path).map_err(mlua::Error::external)?;
                    lua.load(&code).exec()?;
                }
            }
        }

        Ok(ModHost {
            lua,
            pending_blocks: pending,
        })
    }

    pub fn call_on_load(&self) -> Result<()> {
        if let Some(f) = self.lua.globals().get::<Option<Function>>("on_load")? {
            f.call::<()>(())?;
        }
        Ok(())
    }

    pub fn call_on_place(&self, x: i64, y: i64, z: i64, name: &str) -> Result<()> {
        if let Some(f) = self.lua.globals().get::<Option<Function>>("on_place")? {
            f.call::<()>((x, y, z, name))?;
        }
        Ok(())
    }

    pub fn call_on_break(&self, x: i64, y: i64, z: i64, name: &str) -> Result<()> {
        if let Some(f) = self.lua.globals().get::<Option<Function>>("on_break")? {
            f.call::<()>((x, y, z, name))?;
        }
        Ok(())
    }

    pub fn call_on_tick(&self, tick: i64) -> Result<()> {
        if let Some(f) = self.lua.globals().get::<Option<Function>>("on_tick")? {
            f.call::<()>(tick)?;
        }
        Ok(())
    }
}
