//! Settings window: appearance settings in their own window.

use gpui::*;

use crate::{
    theme::{ActiveTheme, TextSize},
    views::appearance,
};

/// Initial size of the settings window.
pub const SETTINGS_WINDOW_SIZE: Size<Pixels> = Size {
    width: px(360.),
    height: px(560.),
};

/// Smallest allowed settings window size.
pub const SETTINGS_MIN_SIZE: Size<Pixels> = Size {
    width: px(320.),
    height: px(360.),
};

/// Root view for the dedicated settings window.
pub struct SettingsWindow;

impl SettingsWindow {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .id("settings_scroll")
            .font_family("Inter")
            .text_size(theme.text_size(TextSize::Body))
            .bg(theme.background)
            .text_color(theme.foreground)
            .size_full()
            .flex()
            .flex_col()
            .p(theme.metrics.pad * 2.0)
            .overflow_y_scroll()
            .child(appearance::render(cx))
    }
}
