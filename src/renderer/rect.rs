use crate::horizon_api::{self, Color};

pub fn fill(x: f32, y: f32, w: f32, h: f32, color: Color) {
    horizon_api::draw_rect(x, y, w, h, color);
}

pub fn outline(x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Color) {
    horizon_api::draw_rect_outline(x, y, w, h, thickness, color);
}

pub fn gradient(x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color) {
    horizon_api::draw_rect_gradient(x, y, w, h, top, bottom);
}

/// Rounded-corner look using stacked rects (backend-agnostic).
pub fn rounded(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    if radius <= 0.0 {
        fill(x, y, w, h, color);
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5);
    fill(x + r, y, w - 2.0 * r, h, color);
    fill(x, y + r, w, h - 2.0 * r, color);
    // Corner blocks approximated with small squares
    fill(x, y + r * 0.3, r, h - r * 0.6, color);
    fill(x + w - r, y + r * 0.3, r, h - r * 0.6, color);
}

pub fn rounded_outline(x: f32, y: f32, w: f32, h: f32, radius: f32, thickness: f32, color: Color) {
    if radius <= 0.0 {
        outline(x, y, w, h, thickness, color);
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5);
    outline(x + r, y, w - 2.0 * r, h, thickness, color);
    outline(x, y + r, w, h - 2.0 * r, thickness, color);
    outline(x, y + r * 0.3, r, h - r * 0.6, thickness, color);
    outline(x + w - r, y + r * 0.3, r, h - r * 0.6, thickness, color);
}

pub fn circle(cx: f32, cy: f32, radius: f32, color: Color) {
    horizon_api::draw_circle(cx, cy, radius, color);
}

pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Color) {
    horizon_api::draw_line(x1, y1, x2, y2, thickness, color);
}

/// Soft drop shadow under a panel
pub fn panel_shadow(x: f32, y: f32, w: f32, h: f32) {
    fill(x + 3.0, y + 4.0, w, h, horizon_api::rgba(0, 0, 0, 70));
    fill(x + 2.0, y + 2.0, w, h, horizon_api::rgba(0, 0, 0, 110));
  }
