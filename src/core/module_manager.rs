use crate::core::module::Module;
use crate::horizon_api::{self, GameSnapshot};

pub struct ModuleManager {
    modules: Vec<Box<dyn Module>>,
    pub menu_open: bool,
    pub hud_edit_mode: bool,
    last_save_ms: u64,
    snap: GameSnapshot,
}

impl ModuleManager {
    pub fn new() -> Self {
        let mut s = Self {
            modules: Vec::new(),
            menu_open: false,
            hud_edit_mode: false,
            last_save_ms: 0,
            snap: GameSnapshot::default(),
        };
        crate::modules::register_all(&mut s.modules);
        crate::core::config::load(&mut s);
        s
    }

    pub fn add(&mut self, m: Box<dyn Module>) {
        self.modules.push(m);
    }

    pub fn all_modules(&self) -> &[Box<dyn Module>] { &self.modules }

    pub fn get_mut_by_name(&mut self, name: &str) -> Option<&mut Box<dyn Module>> {
        self.modules.iter_mut().find(|m| m.name() == name)
    }

    pub fn get_mut_by_id(&mut self, id: u32) -> Option<&mut Box<dyn Module>> {
        self.modules.iter_mut().find(|m| m.id() == id)
    }

    pub fn tick(&mut self) {
        self.snap = horizon_api::snapshot();

        if horizon_api::was_key_pressed(horizon_api::KEY_RSHIFT) {
            self.menu_open = !self.menu_open;
            self.hud_edit_mode = false;
        }

        for m in &mut self.modules {
            if m.enabled() {
                m.update(&self.snap);
            }
        }

        for m in &mut self.modules {
            if m.enabled() && m.has_hud() {
                m.render_hud(&self.snap);
            }
        }

        // Clone snapshot to avoid borrow conflict with &mut self
        let snap_clone = self.snap.clone();

        if self.menu_open {
            crate::ui::mod_menu::draw(self, &snap_clone);
        }
        if self.hud_edit_mode {
            crate::ui::hud_editor::draw(self, &snap_clone);
        }

        let now = horizon_api::now_ms();
        if now.saturating_sub(self.last_save_ms) > 5000 {
            crate::core::config::save(self);
            self.last_save_ms = now;
        }
    }
}

impl Default for ModuleManager {
    fn default() -> Self { Self::new() }
}
