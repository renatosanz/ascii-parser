use std::sync::Arc;

use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::theme::{ActiveTheme, TextSize, tucked};

#[derive(IntoElement)]
pub struct Dropdown {
    id: ElementId,
    selected: SharedString,
    options: Vec<SharedString>,
    on_change: Option<Box<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>>,
    disabled: bool,
}

impl Dropdown {
    pub fn new(
        id: impl Into<ElementId>,
        selected: impl Into<SharedString>,
        options: Vec<SharedString>,
    ) -> Self {
        Dropdown {
            id: id.into(),
            selected: selected.into(),
            options,
            on_change: None,
            disabled: false,
        }
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let open = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "open".into()),
            cx,
            |_, _| false,
        );
        let trigger_bounds = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "trigger-bounds".into()),
            cx,
            |_, _| None::<Bounds<Pixels>>,
        );
        // Captured during the previous frame, so the menu can flip before it overflows.
        let known_bounds = *trigger_bounds.read(cx);
        let record_bounds = {
            let trigger_bounds = trigger_bounds.clone();
            move |children: Vec<Bounds<Pixels>>, _: &mut Window, cx: &mut App| {
                let Some(bounds) = children.first().copied() else {
                    return;
                };
                trigger_bounds.update(cx, |slot, cx| {
                    if *slot != Some(bounds) {
                        *slot = Some(bounds);
                        cx.notify();
                    }
                });
            }
        };
        let is_open = *open.read(cx) && !self.disabled;
        let id = self.id.clone();

        let on_change: Arc<Option<Box<dyn Fn(&SharedString, &mut Window, &mut App)>>> =
            Arc::new(self.on_change);
        let selected = self.selected;
        let options = self.options;
        let disabled = self.disabled;
        let trigger_bg = if disabled {
            theme.muted
        } else {
            theme.secondary
        };
        let trigger_text = if disabled {
            theme.muted_foreground
        } else {
            theme.foreground
        };
        let border = theme.border;
        let foreground = theme.foreground;
        let muted_foreground = theme.muted_foreground;
        let popover = theme.popover;
        let selection = theme.selection;
        let secondary_hover = theme.secondary_hover;
        let overlay = theme.overlay;
        let radius = theme.radius;
        let control_radius = theme.control_radius();
        let item_radius = tucked(radius, window);
        let field = theme.metrics.field;
        let pad = theme.metrics.pad;
        let text = theme.text_size(TextSize::Small);
        let tiny = theme.text_size(TextSize::Tiny);

        let toggle = {
            let open = open.clone();
            move |_: &MouseDownEvent, _: &mut Window, cx: &mut App| {
                if disabled {
                    return;
                }
                open.update(cx, |open, cx| {
                    *open = !*open;
                    cx.notify();
                });
            }
        };

        let close = {
            let open = open.clone();
            move |_: &MouseDownEvent, _: &mut Window, cx: &mut App| {
                open.update(cx, |open, cx| {
                    *open = false;
                    cx.notify();
                });
            }
        };

        div()
            .relative()
            .flex()
            .flex_col()
            .child(
                div().on_children_prepainted(record_bounds).child(
                    div()
                        .id(id.clone())
                        .flex()
                        .items_center()
                        .justify_between()
                        .h(field)
                        .px(pad * 1.5)
                        .rounded(control_radius)
                        .border_1()
                        .border_color(border)
                        .bg(trigger_bg)
                        .text_size(text)
                        .text_color(trigger_text)
                        .on_mouse_down(MouseButton::Left, toggle)
                        .child(selected.clone())
                        .child(
                            div()
                                .text_size(tiny)
                                .text_color(muted_foreground)
                                .child("▾"),
                        ),
                ),
            )
            .when(is_open, move |this| {
                let list = div()
                    .id(format!("list_options_{id}"))
                    .flex()
                    .flex_col()
                    .max_h(field * 4.0)
                    // Inset the rows so their fills stay clear of the rounded border.
                    .p(pad * 0.5)
                    .overflow_y_scroll()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .bg(popover)
                    .shadow_sm()
                    .text_size(text)
                    .children(options.into_iter().enumerate().map(|(ix, option)| {
                        let is_selected = option == selected;
                        let on_change = on_change.clone();
                        let open = open.clone();
                        let option_for_handler = option.clone();

                        div()
                            .id(format!("dropdown-option-{id}-{ix}"))
                            .px(pad * 1.5)
                            .py(pad)
                            .rounded(item_radius)
                            .text_size(text)
                            .text_color(foreground)
                            .when(is_selected, |this| this.bg(selection))
                            .hover(move |this| this.bg(secondary_hover))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                open.update(cx, |open, cx| {
                                    *open = false;
                                    cx.notify();
                                });
                                if let Some(on_change) = on_change.as_ref() {
                                    on_change(&option_for_handler, window, cx);
                                }
                            })
                            .child(option)
                    }));

                // Attach to the trigger so gpui flips it above and snaps it to the window
                // edges. Falls back to below the trigger until the first frame is measured.
                let menu = if let Some(bounds) = known_bounds {
                    anchored()
                        .attach(bounds, Anchor::BottomLeft)
                        .offset(point(px(0.), pad * 0.5))
                        .child(list.w(bounds.size.width))
                        .into_any_element()
                } else {
                    list.absolute()
                        .top(field + pad * 0.5)
                        .left(px(0.))
                        .w_full()
                        .into_any_element()
                };

                this.child(deferred(
                    anchored().position(point(px(0.), px(0.))).child(
                        div()
                            .id(format!("dropdown-backdrop_{id}"))
                            .occlude()
                            .w(window.viewport_size().width)
                            .h(window.viewport_size().height)
                            .bg(overlay)
                            .on_mouse_down(MouseButton::Left, close),
                    ),
                ))
                .child(deferred(menu))
            })
    }
}
