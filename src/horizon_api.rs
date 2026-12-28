#![allow(dead_code)]
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub type Color = u32;
pub const fn argb(a: u8, r: u8, g: u8, b: u8) -> Color {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}
pub const fn rgb(r: u8, g: u8, b: u8) -> Color { argb(255, r, g, b) }
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color { argb(a, r, g, b) }
pub const TRANSPARENT: Color = 0;
pub const WHITE: Color = 0xFFFF_FFFF;
pub const BLACK: Color = 0xFF00_0000;

pub const KEY_ESCAPE: u32 = 256;
pub const KEY_ENTER: u32 = 257;
pub const KEY_TAB: u32 = 258;
pub const KEY_BACKSPACE: u32 = 259;
pub const KEY_RIGHT: u32 = 262;
pub const KEY_LEFT: u32 = 263;
pub const KEY_DOWN: u32 = 264;
pub const KEY_UP: u32 = 265;
pub const KEY_F: u32 = 70;
pub const KEY_R: u32 = 82;
pub const KEY_C: u32 = 67;
pub const KEY_LSHIFT: u32 = 340;
pub const KEY_LCONTROL: u32 = 341;
pub const KEY_LALT: u32 = 342;
pub const KEY_RSHIFT: u32 = 344;
pub const KEY_RCONTROL: u32 = 345;
pub const KEY_RALT: u32 = 346;

#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerPos { pub x: f32, pub y: f32, pub z: f32 }

#[derive(Clone, Copy, Debug, Default)]
pub struct ArmorPiece { pub item_id: u32, pub durability: u32, pub max_durability: u32 }

#[derive(Clone, Debug, Default)]
pub struct PotionEffect {
    pub id: u32, pub amplifier: u8, pub duration_ticks: i32, pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct ItemInfo {
    pub id: u32, pub name: String, pub count: u32,
    pub durability: u32, pub max_durability: u32,
}

#[derive(Clone, Debug, Default)]
pub struct BlockInfo { pub id: u32, pub name: String, pub distance: f32 }

#[derive(Clone, Debug)]
pub struct GameSnapshot {
    pub screen_w: f32, pub screen_h: f32,
    pub fps: f32, pub tps: f32, pub ping_ms: i32,
    pub player_pos: PlayerPos, pub yaw: f32, pub pitch: f32,
    pub health: f32, pub max_health: f32, pub saturation: f32,
    pub armor: [ArmorPiece; 4],
    pub potions: Vec<PotionEffect>,
    pub held_item: ItemInfo, pub offhand_item: ItemInfo,
    pub arrow_count: i32,
    pub key_forward: bool, pub key_back: bool, pub key_left: bool, pub key_right: bool,
    pub key_jump: bool, pub key_sneak: bool, pub key_sprint: bool,
    pub key_attack: bool, pub key_use: bool,
    pub cps_left: i32, pub cps_right: i32,
    pub biome: String, pub dimension: String,
    pub world_time_ticks: i64, pub day: i64,
    pub server_ip: String, pub player_count: i32,
    pub looking_at_block: Option<BlockInfo>,
    pub bow_charge: f32,
    pub in_game: bool,
    pub playtime_secs: f64,
}

impl Default for GameSnapshot {
    fn default() -> Self {
        Self {
            screen_w: 1280.0, screen_h: 720.0,
            fps: 60.0, tps: 20.0, ping_ms: 0,
            player_pos: Default::default(), yaw: 0.0, pitch: 0.0,
            health: 20.0, max_health: 20.0, saturation: 5.0,
            armor: Default::default(), potions: Vec::new(),
            held_item: Default::default(), offhand_item: Default::default(),
            arrow_count: 0,
            key_forward: false, key_back: false, key_left: false, key_right: false,
            key_jump: false, key_sneak: false, key_sprint: false,
            key_attack: false, key_use: false,
            cps_left: 0, cps_right: 0,
            biome: String::new(), dimension: String::new(),
            world_time_ticks: 0, day: 0,
            server_ip: String::new(), player_count: 0,
            looking_at_block: None, bow_charge: 0.0,
            in_game: true, playtime_secs: 0.0,
        }
    }
}

pub trait HorizonBackend: Send + Sync {
    fn snapshot(&self) -> GameSnapshot;
    fn draw_rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color);
    fn draw_rect_outline(&self, x: f32, y: f32, w: f32, h: f32, t: f32, color: Color);
    fn draw_rect_gradient(&self, x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color);
    fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, t: f32, color: Color);
    fn draw_circle(&self, cx: f32, cy: f32, r: f32, color: Color);
    fn draw_text(&self, x: f32, y: f32, text: &str, color: Color, size: f32, shadow: bool);
    fn measure_text(&self, text: &str, size: f32) -> (f32, f32);
    fn push_clip(&self, x: f32, y: f32, w: f32, h: f32);
    fn pop_clip(&self);
    fn is_key_down(&self, keycode: u32) -> bool;
    fn was_key_pressed(&self, keycode: u32) -> bool;
    fn mouse_pos(&self) -> (f32, f32);
    fn is_mouse_down(&self, button: u8) -> bool;
    fn was_mouse_pressed(&self, button: u8) -> bool;
    fn scroll_delta(&self) -> f32;
    fn text_input(&self) -> String;
    fn read_config(&self, name: &str) -> Option<String>;
    fn write_config(&self, name: &str, content: &str);
    fn log(&self, msg: &str);
    fn play_sound(&self, id: u32, volume: f32, pitch: f32);
    fn current_frame_texture(&self) -> Option<u64>;
    fn previous_frame_texture(&self) -> Option<u64>;
    fn blend_frames(&self, prev: u64, curr: u64, alpha: f32) -> Option<u64>;
    fn present_texture(&self, texture: u64);
}

struct NullState {
    snapshot: GameSnapshot,
    keys_down: HashSet<u32>,
    keys_pressed: HashSet<u32>,
    mouse_pos: (f32, f32),
    mouse_down: HashSet<u8>,
    mouse_pressed: HashSet<u8>,
    scroll: f32,
    text_input: String,
    configs: HashMap<String, String>,
    logs: Vec<String>,
    clip_stack: Vec<(f32, f32, f32, f32)>,
}

pub struct NullBackend { state: Mutex<NullState> }

impl NullBackend {
    pub fn new() -> Self {
        Self { state: Mutex::new(NullState {
            snapshot: GameSnapshot::default(),
            keys_down: HashSet::new(),
            keys_pressed: HashSet::new(),
            mouse_pos: (0.0, 0.0),
            mouse_down: HashSet::new(),
            mouse_pressed: HashSet::new(),
            scroll: 0.0,
            text_input: String::new(),
            configs: HashMap::new(),
            logs: Vec::new(),
            clip_stack: Vec::new(),
        })}
    }
    pub fn set_snapshot(&self, s: GameSnapshot) { self.state.lock().unwrap().snapshot = s; }
    pub fn press_key(&self, k: u32) { let mut s = self.state.lock().unwrap(); s.keys_down.insert(k); s.keys_pressed.insert(k); }
    pub fn release_key(&self, k: u32) { self.state.lock().unwrap().keys_down.remove(&k); }
    pub fn press_mouse(&self, b: u8) { let mut s = self.state.lock().unwrap(); s.mouse_down.insert(b); s.mouse_pressed.insert(b); }
    pub fn release_mouse(&self, b: u8) { self.state.lock().unwrap().mouse_down.remove(&b); }
    pub fn set_mouse_pos(&self, x: f32, y: f32) { self.state.lock().unwrap().mouse_pos = (x, y); }
    pub fn scroll(&self, d: f32) { self.state.lock().unwrap().scroll += d; }
    pub fn type_text(&self, t: &str) { self.state.lock().unwrap().text_input.push_str(t); }
    pub fn clear_frame_input(&self) {
        let mut s = self.state.lock().unwrap();
        s.keys_pressed.clear(); s.mouse_pressed.clear();
        s.scroll = 0.0; s.text_input.clear();
    }
    pub fn take_logs(&self) -> Vec<String> { std::mem::take(&mut self.state.lock().unwrap().logs) }
    pub fn get_config(&self, name: &str) -> Option<String> { self.state.lock().unwrap().configs.get(name).cloned() }
}
impl Default for NullBackend { fn default() -> Self { Self::new() } }

impl HorizonBackend for NullBackend {
    fn snapshot(&self) -> GameSnapshot { self.state.lock().unwrap().snapshot.clone() }
    fn draw_rect(&self, _: f32, _: f32, _: f32, _: f32, _: Color) {}
    fn draw_rect_outline(&self, _: f32, _: f32, _: f32, _: f32, _: f32, _: Color) {}
    fn draw_rect_gradient(&self, _: f32, _: f32, _: f32, _: f32, _: Color, _: Color) {}
    fn draw_line(&self, _: f32, _: f32, _: f32, _: f32, _: f32, _: Color) {}
    fn draw_circle(&self, _: f32, _: f32, _: f32, _: Color) {}
    fn draw_text(&self, _: f32, _: f32, _: &str, _: Color, _: f32, _: bool) {}
    fn measure_text(&self, t: &str, sz: f32) -> (f32, f32) { (t.chars().count() as f32 * sz * 0.6, sz) }
    fn push_clip(&self, x: f32, y: f32, w: f32, h: f32) { self.state.lock().unwrap().clip_stack.push((x, y, w, h)); }
    fn pop_clip(&self) { self.state.lock().unwrap().clip_stack.pop(); }
    fn is_key_down(&self, k: u32) -> bool { self.state.lock().unwrap().keys_down.contains(&k) }
    fn was_key_pressed(&self, k: u32) -> bool { self.state.lock().unwrap().keys_pressed.contains(&k) }
    fn mouse_pos(&self) -> (f32, f32) { self.state.lock().unwrap().mouse_pos }
    fn is_mouse_down(&self, b: u8) -> bool { self.state.lock().unwrap().mouse_down.contains(&b) }
    fn was_mouse_pressed(&self, b: u8) -> bool { self.state.lock().unwrap().mouse_pressed.contains(&b) }
    fn scroll_delta(&self) -> f32 { self.state.lock().unwrap().scroll }
    fn text_input(&self) -> String { self.state.lock().unwrap().text_input.clone() }
    fn read_config(&self, n: &str) -> Option<String> { self.state.lock().unwrap().configs.get(n).cloned() }
    fn write_config(&self, n: &str, c: &str) { self.state.lock().unwrap().configs.insert(n.to_string(), c.to_string()); }
    fn log(&self, m: &str) { self.state.lock().unwrap().logs.push(m.to_string()); }
    fn play_sound(&self, _: u32, _: f32, _: f32) {}
    fn current_frame_texture(&self) -> Option<u64> { None }
    fn previous_frame_texture(&self) -> Option<u64> { None }
    fn blend_frames(&self, _: u64, _: u64, _: f32) -> Option<u64> { None }
    fn present_texture(&self, _: u64) {}
}

static BACKEND: OnceLock<RwLock<Arc<dyn HorizonBackend>>> = OnceLock::new();
fn backend_cell() -> &'static RwLock<Arc<dyn HorizonBackend>> {
    BACKEND.get_or_init(|| RwLock::new(Arc::new(NullBackend::new())))
}
fn backend() -> Arc<dyn HorizonBackend> { backend_cell().read().unwrap().clone() }

pub fn set_backend(b: Arc<dyn HorizonBackend>) { *backend_cell().write().unwrap() = b; }
pub fn install_null_backend() -> Arc<NullBackend> {
    let b = Arc::new(NullBackend::new()); set_backend(b.clone()); b
}

pub fn snapshot() -> GameSnapshot { backend().snapshot() }
pub fn draw_rect(x: f32, y: f32, w: f32, h: f32, c: Color) { backend().draw_rect(x, y, w, h, c); }
pub fn draw_rect_outline(x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) { backend().draw_rect_outline(x, y, w, h, t, c); }
pub fn draw_rect_gradient(x: f32, y: f32, w: f32, h: f32, t: Color, b: Color) { backend().draw_rect_gradient(x, y, w, h, t, b); }
pub fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color) { backend().draw_line(x1, y1, x2, y2, t, c); }
pub fn draw_circle(cx: f32, cy: f32, r: f32, c: Color) { backend().draw_circle(cx, cy, r, c); }
pub fn draw_text(x: f32, y: f32, t: &str, c: Color, sz: f32, sh: bool) { backend().draw_text(x, y, t, c, sz, sh); }
pub fn measure_text(t: &str, sz: f32) -> (f32, f32) { backend().measure_text(t, sz) }
pub fn push_clip(x: f32, y: f32, w: f32, h: f32) { backend().push_clip(x, y, w, h); }
pub fn pop_clip() { backend().pop_clip(); }
pub fn is_key_down(k: u32) -> bool { backend().is_key_down(k) }
pub fn was_key_pressed(k: u32) -> bool { backend().was_key_pressed(k) }
pub fn mouse_pos() -> (f32, f32) { backend().mouse_pos() }
pub fn is_mouse_down(b: u8) -> bool { backend().is_mouse_down(b) }
pub fn was_mouse_pressed(b: u8) -> bool { backend().was_mouse_pressed(b) }
pub fn scroll_delta() -> f32 { backend().scroll_delta() }
pub fn text_input() -> String { backend().text_input() }
pub fn read_config(n: &str) -> Option<String> { backend().read_config(n) }
pub fn write_config(n: &str, c: &str) { backend().write_config(n, c); }
pub fn log(m: &str) { backend().log(m); }
pub fn play_sound(id: u32, v: f32, p: f32) { backend().play_sound(id, v, p); }
pub fn current_frame_texture() -> Option<u64> { backend().current_frame_texture() }
pub fn previous_frame_texture() -> Option<u64> { backend().previous_frame_texture() }
pub fn blend_frames(p: u64, c: u64, a: f32) -> Option<u64> { backend().blend_frames(p, c, a) }
pub fn present_texture(t: u64) { backend().present_texture(t); }

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}
pub fn now_secs() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}pub fn clear_frame_input_hook() {
    // Backend-specific; NullBackend uses its own. Horizon Launcher implements clear_frame_input on its side.
}
