use gpui::{prelude::FluentBuilder, *};

use crate::theme::{ActiveTheme, TextSize};

/// Width of the switch track.
const TRACK_WIDTH: Pixels = px(36.0);
/// Height of the switch track.
const TRACK_HEIGHT: Pixels = px(20.0);
/// Inset between the track and its thumb.
const TRACK_PAD: Pixels = px(2.0);
/// Diameter of the thumb.
const THUMB_SIZE: Pixels = px(16.0);

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: SharedString,
    checked: bool,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Switch {
            id: id.into(),
            label: label.into(),
            checked,
            on_click: None,
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let checked = self.checked;

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(theme.metrics.pad * 0.75)
            .cursor_pointer()
            .child(
                div()
                    .text_size(theme.text_size(TextSize::Small))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .child(self.label),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .w(TRACK_WIDTH)
                    .h(TRACK_HEIGHT)
                    .p(TRACK_PAD)
                    .rounded_full()
                    .bg(if checked { theme.primary } else { theme.muted })
                    .when(checked, |this| this.justify_end())
                    .when(!checked, |this| this.justify_start())
                    .child(div().size(THUMB_SIZE).rounded_full().bg(theme.foreground)),
            )
            .when_some(self.on_click, |this, on_click| {
                this.on_click(move |evt, window, cx| (on_click)(evt, window, cx))
            })
    }
}
