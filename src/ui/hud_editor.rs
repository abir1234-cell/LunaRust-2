use crate::core::module_manager::ModuleManager;
use crate::horizon_api::{self, GameSnapshot, KEY_ESCAPE};
use crate::renderer::{rect, text};
use crate::ui::theme::Theme;

pub struct HudEditState {
    pub dragging: Option<u32>,
    pub drag_offset: (f32, f32),
}

static mut HUD_STATE: Option<HudEditState> = None;

pub fn state() -> &'static mut HudEditState {
    unsafe {
        if HUD_STATE.is_none() {
            HUD_STATE = Some(HudEditState {
                dragging: None,
                drag_offset: (0.0, 0.0),
            });
        }
        HUD_STATE.as_mut().unwrap()
    }
}

pub fn draw(mgr: &mut ModuleManager, snap: &GameSnapshot) {
    let theme = Theme::dark();
    let st = state();

    // Grid overlay
    let grid = 20.0;
    let alpha = horizon_api::rgba(130, 100, 255, 30);
    let mut gx = 0.0;
    while gx < snap.screen_w {
        rect::fill(gx, 0.0, 1.0, snap.screen_h, alpha);
        gx += grid;
    }
    let mut gy = 0.0;
    while gy < snap.screen_h {
        rect::fill(0.0, gy, snap.screen_w, 1.0, alpha);
        gy += grid;
    }

    // Header
    text::draw(12.0, 12.0, "HUD Editor — drag elements, Right Shift to save", theme.accent, 12.0);

    // Handle drag
    let (mx, my) = horizon_api::mouse_pos();
    if horizon_api::was_mouse_pressed(0) {
        for m in mgr.all_modules().iter() {
            if m.has_hud() && m.enabled() {
                if let Some((x, y)) = m.hud_pos() {
                    let (w, h) = (200.0_f32, 24.0_f32);
                    if mx >= x - 4.0 && mx <= x + w && my >= y - 4.0 && my <= y + h {
                        st.dragging = Some(m.id());
                        st.drag_offset = (mx - x, my - y);
                        break;
                    }
                }
            }
        }
    }
    if !horizon_api::is_mouse_down(0) {
        st.dragging = None;
    }
    if let Some(id) = st.dragging {
        if let Some(m) = mgr.get_mut_by_id(id) {
            if let Some((x, y)) = m.hud_pos() {
                let nx = (mx - st.drag_offset.0).clamp(0.0, snap.screen_w - 50.0);
                let ny = (my - st.drag_offset.1).clamp(0.0, snap.screen_h - 20.0);
                m.set_hud_pos(nx, ny);
                let _ = (x, y);
            }
        }
    }

    // Draw bounding boxes for all enabled HUD modules
    for m in mgr.all_modules().iter() {
        if m.enabled() && m.has_hud() {
            if let Some((x, y)) = m.hud_pos() {
                let is_dragging = st.dragging == Some(m.id());
                let outline = if is_dragging { theme.accent } else { theme.border_focus };
                rect::outline(x - 4.0, y - 4.0, 204.0, 28.0, 1.0, outline);
                text::draw(x, y - 12.0, m.name(), theme.text_muted, 7.0);
            }
        }
    }

    if horizon_api::was_key_pressed(KEY_ESCAPE) {
        mgr.hud_edit_mode = false;
        st.dragging = None;
    }
}
