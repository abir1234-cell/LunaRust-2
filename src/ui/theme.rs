use crate::horizon_api::{self, Color};

pub struct Theme {
    pub bg_panel: Color,
    pub bg_header: Color,
    pub bg_sidebar: Color,
    pub bg_item: Color,
    pub bg_item_hover: Color,
    pub bg_item_active: Color,
    pub bg_input: Color,
    pub bg_toggle_off: Color,
    pub bg_toggle_on: Color,
    pub accent: Color,
    pub accent_dim: Color,
    pub text: Color,
    pub text_dim: Color,
    pub text_muted: Color,
    pub border: Color,
    pub border_focus: Color,
    pub danger: Color,
    pub success: Color,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            bg_panel: horizon_api::rgba(18, 18, 24, 245),
            bg_header: horizon_api::rgba(28, 28, 38, 255),
            bg_sidebar: horizon_api::rgba(22, 22, 30, 255),
            bg_item: horizon_api::rgba(34, 34, 46, 255),
            bg_item_hover: horizon_api::rgba(46, 46, 62, 255),
            bg_item_active: horizon_api::rgba(58, 58, 82, 255),
            bg_input: horizon_api::rgba(12, 12, 18, 255),
            bg_toggle_off: horizon_api::rgba(60, 60, 72, 255),
            bg_toggle_on: horizon_api::rgb(120, 90, 240),
            accent: horizon_api::rgb(130, 100, 255),
            accent_dim: horizon_api::rgb(90, 70, 180),
            text: horizon_api::rgb(235, 235, 245),
            text_dim: horizon_api::rgb(170, 170, 190),
            text_muted: horizon_api::rgb(110, 110, 130),
            border: horizon_api::rgba(60, 60, 80, 255),
            border_focus: horizon_api::rgb(130, 100, 255),
            danger: horizon_api::rgb(230, 90, 90),
            success: horizon_api::rgb(90, 210, 130),
        }
    }
}
