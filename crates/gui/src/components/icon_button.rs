use gpui::{prelude::FluentBuilder, *};

use crate::theme::{ActiveTheme, TextSize};

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: &'static [u8],
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    disabled: bool,
    compact: bool,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: &'static [u8]) -> Self {
        IconButton {
            id: id.into(),
            icon,
            on_click: None,
            disabled: false,
            compact: false,
        }
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let disabled = self.disabled;
        let size = if self.compact {
            theme.metrics.control_small
        } else {
            theme.metrics.control
        };
        let icon_size = if self.compact {
            theme.text_size(TextSize::Small)
        } else {
            theme.font_size
        };
        let background = if disabled {
            theme.muted
        } else {
            theme.secondary
        };
        let icon_color = if disabled {
            theme.muted_foreground
        } else {
            theme.foreground
        };
        let hover = theme.secondary_hover;

        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .size(size)
            .rounded(theme.control_radius())
            .border_1()
            .border_color(theme.border)
            .bg(background)
            .when(!disabled, |this| this.hover(move |style| style.bg(hover)))
            .when_some(self.on_click, |this, on_click| {
                if disabled {
                    this
                } else {
                    this.on_click(move |evt, window, cx| (on_click)(evt, window, cx))
                }
            })
            .child(svg().size(icon_size).data(self.icon).text_color(icon_color))
    }
}
