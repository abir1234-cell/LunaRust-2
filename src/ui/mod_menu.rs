use crate::core::module::{Category, Module};
use crate::core::module_manager::ModuleManager;
use crate::horizon_api::{self, GameSnapshot, KEY_BACKSPACE, KEY_ESCAPE, KEY_TAB};
use crate::renderer::{rect, text};
use crate::ui::theme::Theme;
use crate::ui::widgets;

pub struct MenuState {
    pub search: String,
    pub selected_category: Option<Category>,
    pub scroll: f32,
    pub selected_module: Option<u32>,
    pub last_click: (f32, f32),
}

static mut MENU_STATE: Option<MenuState> = None;

pub fn state() -> &'static mut MenuState {
    unsafe {
        if MENU_STATE.is_none() {
            MENU_STATE = Some(MenuState {
                search: String::new(),
                selected_category: None,
                scroll: 0.0,
                selected_module: None,
                last_click: (0.0, 0.0),
            });
        }
        MENU_STATE.as_mut().unwrap()
    }
}

pub fn draw(mgr: &mut ModuleManager, snap: &GameSnapshot) {
    let theme = Theme::dark();
    let st = state();
    let sw = snap.screen_w;
    let sh = snap.screen_h;

    // Dim background
    rect::fill(0.0, 0.0, sw, sh, horizon_api::rgba(0, 0, 0, 140));

    // Panel dimensions
    let panel_w = (sw * 0.85).min(560.0);
    let panel_h = (sh * 0.80).min(420.0);
    let px = (sw - panel_w) * 0.5;
    let py = (sh - panel_h) * 0.5;

    // Panel
    rect::panel_shadow(px, py, panel_w, panel_h);
    rect::rounded(px, py, panel_w, panel_h, 8.0, theme.bg_panel);
    rect::rounded_outline(px, py, panel_w, panel_h, 8.0, 1.5, theme.border);

    // Header
    let header_h = 42.0;
    rect::rounded(px, py, panel_w, header_h, 8.0, theme.bg_header);
    text::draw(px + 16.0, py + 14.0, "LunaRust", theme.accent, 16.0);
    text::draw(px + 110.0, py + 18.0, "Mod Menu", theme.text_dim, 11.0);
    let close_x = px + panel_w - 36.0;
    let close_y = py + 10.0;
    rect::rounded(close_x, close_y, 22.0, 22.0, 4.0, theme.bg_item);
    text::draw(close_x + 6.0, close_y + 4.0, "X", theme.text, 11.0);
    if horizon_api::was_mouse_pressed(0) {
        let (mx, my) = horizon_api::mouse_pos();
        if mx >= close_x && mx <= close_x + 22.0 && my >= close_y && my <= close_y + 22.0 {
            mgr.menu_open = false;
            return;
        }
    }

    // Search bar
    let search_x = px + 16.0;
    let search_y = py + header_h + 10.0;
    let search_w = panel_w - 32.0;
    let search_h = 26.0;
    widgets::draw_text_field(search_x, search_y, search_w, search_h, &st.search, true, &theme);
    // Handle text input
    for c in horizon_api::text_input().chars() {
        if c.is_ascii_graphic() || c == ' ' {
            if st.search.len() < 40 {
                st.search.push(c);
            }
        }
    }
    if horizon_api::was_key_pressed(KEY_BACKSPACE) && !st.search.is_empty() {
        st.search.pop();
    }
    if horizon_api::was_key_pressed(KEY_ESCAPE) {
        mgr.menu_open = false;
        return;
    }

    // Sidebar + content
    let sidebar_w = 120.0;
    let body_y = search_y + search_h + 10.0;
    let body_h = py + panel_h - body_y - 10.0;
    rect::rounded(px + 16.0, body_y, sidebar_w, body_h, 6.0, theme.bg_sidebar);

    // Sidebar categories
    let cats: [(Option<Category>, &str); 6] = [
        (None, "All"),
        (Some(Category::Hud), "HUD"),
        (Some(Category::Movement), "Movement"),
        (Some(Category::Render), "Render"),
        (Some(Category::Misc), "Misc"),
        (Some(Category::FrameGen), "FrameGen"),
    ];
    let mut cy = body_y + 8.0;
    for (cat, label) in cats {
        let active = st.selected_category == cat;
        let bg = if active { theme.bg_item_active } else { theme.bg_item };
        rect::rounded(px + 24.0, cy, sidebar_w - 16.0, 24.0, 4.0, bg);
        let color = if active { theme.accent } else { theme.text_dim };
        text::draw(px + 34.0, cy + 7.0, label, color, 10.0);
        if horizon_api::was_mouse_pressed(0) {
            let (mx, my) = horizon_api::mouse_pos();
            if mx >= px + 24.0 && mx <= px + sidebar_w + 8.0 && my >= cy && my <= cy + 24.0 {
                st.selected_category = cat;
                st.scroll = 0.0;
            }
        }
        cy += 28.0;
    }

    // Content area
    let content_x = px + sidebar_w + 26.0;
    let content_w = panel_w - sidebar_w - 26.0 - 16.0;
    let content_y = body_y;
    let content_h = body_h;

    // Split: left = module list, right = settings
    let settings_w = (content_w * 0.45).min(190.0);
    let list_w = content_w - settings_w - 10.0;

    // Module list
    rect::rounded(content_x, content_y, list_w, content_h, 6.0, theme.bg_sidebar);
    let item_h = 26.0;
    let mut filtered: Vec<(usize, u32, String, bool)> = Vec::new();
    for (i, m) in mgr.all_modules().iter().enumerate() {
        if let Some(sel) = st.selected_category {
            if m.category() != sel {
                continue;
            }
        }
        if !st.search.is_empty() && !m.name().to_lowercase().contains(&st.search.to_lowercase()) {
            continue;
        }
        filtered.push((i, m.id(), m.name().to_string(), m.enabled()));
    }
    let total_h = filtered.len() as f32 * item_h + 16.0;

    // Scroll
    let scroll_delta = horizon_api::scroll_delta();
    if scroll_delta != 0.0 {
        st.scroll -= scroll_delta * 20.0;
    }
    let max_scroll = (total_h - content_h + 16.0).max(0.0);
    st.scroll = st.scroll.clamp(0.0, max_scroll);

    horizon_api::push_clip(content_x, content_y + 8.0, list_w, content_h - 16.0);
    let mut y = content_y + 8.0 - st.scroll;
    for (i, id, name, enabled) in &filtered {
        if y + item_h < content_y || y > content_y + content_h {
            y += item_h;
            continue;
        }
        let selected = st.selected_module == Some(*id);
        let bg = if selected {
            theme.bg_item_active
        } else {
            theme.bg_item
        };
        let ix = content_x + 8.0;
        let iw = list_w - 16.0;
        rect::rounded(ix, y, iw, item_h - 4.0, 4.0, bg);

        let (mx, my) = horizon_api::mouse_pos();
        let hover = mx >= ix && mx <= ix + iw && my >= y && my <= y + item_h - 4.0;
        if hover {
            rect::rounded(ix, y, iw, item_h - 4.0, 4.0, theme.bg_item_hover);
        }

        // Toggle button on right
        let toggle_x = ix + iw - 42.0;
        let toggle_y = y + 4.0;
        let toggle = widgets::draw_toggle(toggle_x, toggle_y, *enabled, &theme);

        // Click toggle
        if horizon_api::was_mouse_pressed(0) {
            if mx >= toggle_x && mx <= toggle_x + 34.0 && my >= toggle_y && my <= toggle_y + 18.0 {
                if let Some(m) = mgr.get_mut_by_id(*id) {
                    m.set_enabled(!*enabled);
                }
            }
        }

        // Click row to select
        if horizon_api::was_mouse_pressed(0) && !(mx >= toggle_x && mx <= toggle_x + 34.0 && my >= toggle_y && my <= toggle_y + 18.0) {
            if mx >= ix && mx <= ix + iw && my >= y && my <= y + item_h - 4.0 {
                st.selected_module = Some(*id);
            }
        }

        let color = if *enabled { theme.text } else { theme.text_dim };
        text::draw(ix + 8.0, y + 7.0, name, color, 10.0);
        y += item_h;
        let _ = (i, toggle);
    }
    horizon_api::pop_clip();

    // Scrollbar
    widgets::draw_scrollbar(
        content_x + list_w - 6.0,
        content_y + 8.0,
        content_h - 16.0,
        total_h,
        content_h - 16.0,
        st.scroll,
        &theme,
    );

    // Settings panel
    let settings_x = content_x + list_w + 10.0;
    rect::rounded(settings_x, content_y, settings_w, content_h, 6.0, theme.bg_sidebar);
    if let Some(sel_id) = st.selected_module {
        if let Some(m) = mgr.get_mut_by_id(sel_id) {
            render_settings(m, settings_x, content_y, settings_w, content_h, &theme);
        }
    } else {
        text::draw(settings_x + 12.0, content_y + 12.0, "Select a module", theme.text_muted, 10.0);
    }

    // Footer hint
    let hint = "Right Shift to close  |  Scroll to navigate";
    text::draw_centered(px + panel_w * 0.5, py + panel_h - 14.0, hint, theme.text_muted, 8.0);

    let _ = KEY_TAB;
}

fn render_settings(m: &mut Box<dyn Module>, x: f32, y: f32, w: f32, h: f32, theme: &Theme) {
    let mut cy = y + 10.0;
    text::draw(x + 10.0, cy, m.name(), theme.accent, 11.0);
    cy += 16.0;
    text::draw(x + 10.0, cy, m.description(), theme.text_dim, 8.0);
    cy += 14.0;

    let settings = m.settings();
    if settings.is_empty() {
        text::draw(x + 10.0, cy, "No settings", theme.text_muted, 9.0);
        return;
    }

    horizon_api::push_clip(x, y, w, h);
    for (key, val) in &settings {
        if cy > y + h - 20.0 {
            break;
        }
        text::draw(x + 10.0, cy, key, theme.text_dim, 9.0);
        cy += 12.0;
        let is_bool = val == "0" || val == "1";
        if is_bool {
            let enabled = val == "1";
            let tx = x + w - 44.0;
            widgets::draw_toggle(tx, cy - 2.0, enabled, theme);
            if horizon_api::was_mouse_pressed(0) {
                let (mx, my) = horizon_api::mouse_pos();
                if mx >= tx && mx <= tx + 34.0 && my >= cy - 2.0 && my <= cy + 16.0 {
                    let new_val = if enabled { "0" } else { "1" };
                    m.set_setting(key, new_val);
                }
            }
            cy += 22.0;
        } else {
            if let Ok(fval) = val.parse::<f32>() {
                let min = 0.0_f32;
                let max = if fval > 100.0 { fval * 2.0 } else { 100.0 };
                let sw = w - 20.0;
                widgets::draw_slider(x + 10.0, cy + 4.0, sw, fval, min, max, theme);
                if horizon_api::is_mouse_down(0) {
                    let (mx, _) = horizon_api::mouse_pos();
                    if mx >= x + 10.0 && mx <= x + 10.0 + sw && horizon_api::was_mouse_pressed(0) {
                        let t = ((mx - (x + 10.0)) / sw).clamp(0.0, 1.0);
                        let new_val = min + t * (max - min);
                        m.set_setting(key, &format!("{:.2}", new_val));
                    }
                }
                cy += 24.0;
            } else {
                text::draw(x + w - 12.0 - text::width(val, 9.0), cy - 10.0, val, theme.text, 9.0);
            }
        }
    }
    horizon_api::pop_clip();
}
