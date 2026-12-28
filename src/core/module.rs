use crate::horizon_api::{self, GameSnapshot};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Hud,
    Movement,
    Render,
    Misc,
    FrameGen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToggleState {
    Off,
    On,
}

/// Every module implements this.
pub trait Module: Send + Sync {
    fn id(&self) -> u32;
    fn name(&self) -> &str;
    fn category(&self) -> Category;
    fn description(&self) -> &str { "" }

    fn enabled(&self) -> bool;
    fn set_enabled(&mut self, v: bool);

    fn toggle(&mut self) {
        let v = !self.enabled();
        self.set_enabled(v);
    }

    /// Settings as key-value strings (for config save/load + settings UI)
    fn settings(&self) -> Vec<(String, String)> { Vec::new() }
    fn set_setting(&mut self, _key: &str, _value: &str) {}

    /// HUD editor position (optional)
    fn hud_pos(&self) -> Option<(f32, f32)> { None }
    fn set_hud_pos(&mut self, _x: f32, _y: f32) {}
    fn has_hud(&self) -> bool { false }

    /// Called every frame while enabled.
    fn update(&mut self, _snap: &GameSnapshot) {}

    /// Called to render HUD element if has_hud().
    fn render_hud(&mut self, _snap: &GameSnapshot) {}

    /// FrameGen hook (optional)
    fn framegen_mult(&self) -> u32 { 1 }
}

pub fn parse_bool(s: &str) -> bool {
    matches!(s, "1" | "true" | "on" | "ON" | "On")
}

pub fn bool_str(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

pub fn parse_f32(s: &str, def: f32) -> f32 {
    s.parse().unwrap_or(def)
}

pub fn parse_i32(s: &str, def: i32) -> i32 {
    s.parse().unwrap_or(def)
}

/// Simple HUD helper: draw text with dark background box
pub fn hud_text(x: f32, y: f32, text: &str, color: u32, size: f32) -> (f32, f32) {
    let (w, h) = horizon_api::measure_text(text, size);
    horizon_api::draw_rect(
        x - 3.0,
        y - 2.0,
        w + 6.0,
        h + 4.0,
        horizon_api::rgba(0, 0, 0, 160),
    );
    horizon_api::draw_text(x, y, text, color, size, true);
    (w, h)
}
