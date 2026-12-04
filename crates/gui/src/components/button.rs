use gpui::{prelude::FluentBuilder, *};

use crate::theme::{ActiveTheme, TextSize};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonVariant {
    Primary,
    Secondary,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    disabled: bool,
    variant: ButtonVariant,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: SharedString) -> Self {
        Button {
            id: id.into(),
            label,
            on_click: None,
            disabled: false,
            variant: ButtonVariant::Primary,
        }
    }

    pub fn secondary(mut self) -> Self {
        self.variant = ButtonVariant::Secondary;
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

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let disabled = self.disabled;
        let variant = self.variant;

        let (background, text, hover) = match (variant, disabled) {
            (_, true) => (theme.muted, theme.muted_foreground, theme.muted),
            (ButtonVariant::Primary, false) => {
                (theme.primary, theme.primary_foreground, theme.primary_hover)
            }
            (ButtonVariant::Secondary, false) => {
                (theme.secondary, theme.foreground, theme.secondary_hover)
            }
        };

        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .h(theme.metrics.control)
            .px(theme.metrics.pad * 2.0)
            .rounded(theme.control_radius())
            .text_size(theme.text_size(TextSize::Small))
            .font_weight(FontWeight::MEDIUM)
            .text_color(text)
            .bg(background)
            .when(variant == ButtonVariant::Secondary && !disabled, |this| {
                this.border_1().border_color(theme.border)
            })
            .when(!disabled, |this| this.hover(move |style| style.bg(hover)))
            .when_some(self.on_click, |this, on_click| {
                if disabled {
                    this
                } else {
                    this.on_click(move |evt, window, cx| (on_click)(evt, window, cx))
                }
            })
            .child(self.label)
    }
}
