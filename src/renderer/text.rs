use crate::horizon_api::{self, Color};

pub fn draw(x: f32, y: f32, text: &str, color: Color, size: f32) {
    horizon_api::draw_text(x, y, text, color, size, true);
}

pub fn draw_shadow(x: f32, y: f32, text: &str, color: Color, size: f32) {
    horizon_api::draw_text(x + 1.0, y + 1.0, text, horizon_api::rgba(0, 0, 0, 180), size, false);
    horizon_api::draw_text(x, y, text, color, size, false);
}

pub fn width(text: &str, size: f32) -> f32 {
    horizon_api::measure_text(text, size).0
}

pub fn height(size: f32) -> f32 {
    size + 2.0
}

pub fn draw_centered(cx: f32, y: f32, text: &str, color: Color, size: f32) {
    let w = width(text, size);
    horizon_api::draw_text(cx - w * 0.5, y, text, color, size, true);
}

pub fn draw_right(rx: f32, y: f32, text: &str, color: Color, size: f32) {
    let w = width(text, size);
    horizon_api::draw_text(rx - w, y, text, color, size, true);
}
