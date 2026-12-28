use crate::horizon_api::{self, Color};
use crate::renderer::{rect, text};
use crate::ui::theme::Theme;

pub fn draw_toggle(x: f32, y: f32, enabled: bool, theme: &Theme) -> bool {
    let w = 34.0;
    let h = 18.0;
    let bg = if enabled { theme.bg_toggle_on } else { theme.bg_toggle_off };
    rect::rounded(x, y, w, h, 9.0, bg);
    let knob_x = if enabled { x + w - 9.0 } else { x + 9.0 };
    rect::circle(knob_x, y + h * 0.5, 7.0, horizon_api::WHITE);
    enabled
}

pub fn draw_slider(x: f32, y: f32, w: f32, value: f32, min: f32, max: f32, theme: &Theme) {
    let h = 6.0;
    rect::rounded(x, y, w, h, 3.0, theme.bg_toggle_off);
    let t = ((value - min) / (max - min)).clamp(0.0, 1.0);
    let filled = w * t;
    if filled > 0.0 {
        rect::rounded(x, y, filled, h, 3.0, theme.accent);
    }
    rect::circle(x + filled, y + h * 0.5, 5.0, horizon_api::WHITE);
}

pub fn draw_text_field(x: f32, y: f32, w: f32, h: f32, value: &str, focused: bool, theme: &Theme) {
    let border_color = if focused { theme.border_focus } else { theme.border };
    rect::rounded(x, y, w, h, 4.0, theme.bg_input);
    rect::rounded_outline(x, y, w, h, 4.0, 1.0, border_color);
    let pad = 8.0;
    if value.is_empty() && !focused {
        text::draw(x + pad, y + (h - 10.0) * 0.5, "Search...", theme.text_muted, 10.0);
    } else {
        let mut display = value.to_string();
        if focused {
            display.push('|');
        }
        text::draw(x + pad, y + (h - 10.0) * 0.5, &display, theme.text, 10.0);
    }
}

pub fn draw_button(x: f32, y: f32, w: f32, h: f32, label: &str, bg: Color, fg: Color) {
    rect::rounded(x, y, w, h, 4.0, bg);
    let (tw, th) = horizon_api::measure_text(label, 10.0);
    horizon_api::draw_text(x + (w - tw) * 0.5, y + (h - th) * 0.5, label, fg, 10.0, true);
}

pub fn draw_scrollbar(x: f32, y: f32, h: f32, content_h: f32, view_h: f32, scroll: f32, theme: &Theme) {
    if content_h <= view_h {
        return;
    }
    let bar_h = (h * view_h / content_h).max(20.0);
    let max_scroll = (content_h - view_h).max(1.0);
    let t = (scroll / max_scroll).clamp(0.0, 1.0);
    let bar_y = y + t * (h - bar_h);
    rect::rounded(x, y, 4.0, h, 2.0, horizon_api::rgba(40, 40, 55, 180));
    rect::rounded(x, bar_y, 4.0, bar_h, 2.0, theme.accent_dim);
}
