pub mod interpolator;
pub mod optical_flow;

use crate::core::module::{hud_text, Category, Module};
use crate::horizon_api::{self, GameSnapshot};

pub struct FrameGenModule {
    pub enabled: bool,
    pub mult: u32,
    pub low_latency: bool,
    pub quality: u8,
    pub real_fps: f32,
    pub generated_fps: f32,
    pub hud: Option<(f32, f32)>,
}

impl FrameGenModule {
    pub fn new() -> Self {
        Self {
            enabled: false,
            mult: 5,
            low_latency: true,
            quality: 1,
            real_fps: 0.0,
            generated_fps: 0.0,
            hud: Some((10.0, 300.0)),
        }
    }
}

impl Module for FrameGenModule {
    fn id(&self) -> u32 { 30 }
    fn name(&self) -> &str { "FrameGen" }
    fn category(&self) -> Category { Category::FrameGen }
    fn description(&self) -> &str { "Frame generation with interpolation" }

    fn enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, v: bool) { self.enabled = v; }

    fn has_hud(&self) -> bool { true }
    fn hud_pos(&self) -> Option<(f32, f32)> { self.hud }
    fn set_hud_pos(&mut self, x: f32, y: f32) { self.hud = Some((x, y)); }

    fn settings(&self) -> Vec<(String, String)> {
        vec![
            ("multiplier".into(), self.mult.to_string()),
            ("low_latency".into(), if self.low_latency { "1".into() } else { "0".into() }),
            ("quality".into(), self.quality.to_string()),
        ]
    }

    fn set_setting(&mut self, key: &str, value: &str) {
        match key {
            "multiplier" => self.mult = value.parse().unwrap_or(5).clamp(1, 5),
            "low_latency" => self.low_latency = value == "1" || value == "true",
            "quality" => self.quality = value.parse().unwrap_or(1).min(2),
            _ => {}
        }
    }

    fn update(&mut self, snap: &GameSnapshot) {
        if !self.enabled { return; }
        self.real_fps = snap.fps;
        self.generated_fps = snap.fps * self.mult as f32;

        let curr = horizon_api::current_frame_texture();
        let prev = horizon_api::previous_frame_texture();
        if let (Some(p), Some(c)) = (prev, curr) {
            for i in 1..self.mult {
                let alpha = i as f32 / self.mult as f32;
                if let Some(tex) = horizon_api::blend_frames(p, c, alpha) {
                    horizon_api::present_texture(tex);
                }
            }
        }
    }

    fn render_hud(&mut self, _snap: &GameSnapshot) {
        let Some((x, y)) = self.hud else { return; };
        let text = format!("Real: {:.0} | Gen: {:.0}", self.real_fps, self.generated_fps);
        hud_text(x, y, &text, horizon_api::rgb(180, 140, 255), 10.0);
    }
}

pub fn register_all(list: &mut Vec<Box<dyn Module>>) {
    list.push(Box::new(FrameGenModule::new()));
}
