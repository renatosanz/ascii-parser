use gpui::*;

use crate::theme::{ActiveTheme, TextSize};

#[derive(IntoElement)]
pub struct Label {
    text: SharedString,
    muted: bool,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Label {
            text: text.into(),
            muted: false,
        }
    }

    pub fn muted(mut self) -> Self {
        self.muted = true;
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let color = if self.muted {
            theme.muted_foreground
        } else {
            theme.foreground
        };

        div()
            .text_size(theme.text_size(TextSize::Label))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .child(self.text)
    }
}
