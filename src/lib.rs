pub mod horizon_api;
pub mod core;
pub mod ui;
pub mod renderer;
pub mod modules;

use std::sync::OnceLock;
use std::sync::Mutex;

static RUNTIME: OnceLock<Mutex<core::module_manager::ModuleManager>> = OnceLock::new();

pub fn runtime() -> &'static Mutex<core::module_manager::ModuleManager> {
    RUNTIME.get_or_init(|| Mutex::new(core::module_manager::ModuleManager::new()))
}

/// Called by Horizon Launcher once per frame.
#[no_mangle]
pub extern "C" fn lunarust_tick() {
    tick_once();
}

/// Called by Horizon Launcher at end of each frame to clear edge inputs.
#[no_mangle]
pub extern "C" fn lunarust_clear_frame_input() {
    horizon_api::clear_frame_input_hook();
}

pub fn tick_once() {
    let mut mgr = runtime().lock().unwrap();
    mgr.tick();
}

/// Install backend from Horizon Launcher (C ABI: pass a pointer your side).
/// Real integration: implement HorizonBackend and call horizon_api::set_backend.
#[no_mangle]
pub extern "C" fn lunarust_version() -> u32 { 0x0001_0000 }
