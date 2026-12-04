//! Appearance settings: flavour, mode, rounding and UI font size.

use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::{
    components::Slider,
    theme::{ActiveTheme, Look, Rounding, TextSize, Theme, ThemeFlavor, ThemeMode, ThemeOverrides},
};

/// Small colour chip in the flavour list.
const SWATCH_SIZE: Pixels = px(12.0);

pub fn render(cx: &mut App) -> impl IntoElement {
    let theme = cx.theme().clone();
    let look = *cx.global::<Look>();

    let flavors = ThemeFlavor::ALL
        .into_iter()
        .enumerate()
        .map(|(index, flavor)| {
            let preview = Theme::for_look(
                Look {
                    flavor,
                    mode: flavor.default_mode(),
                    ..Look::default()
                },
                ThemeOverrides::for_flavor(flavor),
            );
            let selected = flavor == look.flavor;

            div()
                .id(("flavor", index))
                .flex()
                .items_center()
                .gap(theme.metrics.pad * 0.75)
                .px(theme.metrics.pad)
                .py(theme.metrics.pad * 0.5)
                .rounded(theme.control_radius())
                .cursor_pointer()
                .when(selected, |this| this.bg(theme.selection))
                .hover({
                    let hover = theme.table_hover;
                    move |this| this.bg(hover)
                })
                .on_click(move |_, _, cx| {
                    let mut look = *cx.global::<Look>();
                    look.flavor = flavor;
                    look.mode = flavor.default_mode();
                    look.activate(cx);
                })
                .child(
                    div()
                        .flex()
                        .gap(theme.metrics.pad * 0.25)
                        .child(swatch(
                            preview.background,
                            preview.control_radius() * 0.5,
                            theme.border,
                        ))
                        .child(swatch(
                            preview.primary,
                            preview.control_radius() * 0.5,
                            theme.border,
                        ))
                        .child(swatch(
                            preview.foreground,
                            preview.control_radius() * 0.5,
                            theme.border,
                        )),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme.text_size(TextSize::Small))
                        .text_color(theme.foreground)
                        .child(flavor.name()),
                )
        });

    let modes = ThemeMode::ALL.into_iter().enumerate().map(|(index, mode)| {
        choice(
            ("mode", index),
            mode.name(),
            mode == look.mode,
            &theme,
            move |_, _, cx| {
                let mut look = *cx.global::<Look>();
                look.mode = mode;
                look.activate(cx);
            },
        )
    });

    let roundings = Rounding::ALL
        .into_iter()
        .enumerate()
        .map(|(index, rounding)| {
            choice(
                ("rounding", index),
                rounding.name(),
                rounding == look.rounding,
                &theme,
                move |_, _, cx| {
                    let mut look = *cx.global::<Look>();
                    look.rounding = rounding;
                    look.activate(cx);
                },
            )
        });

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap(theme.metrics.pad)
        .p(theme.metrics.pad * 1.5)
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .rounded(theme.radius)
        .child(
            div()
                .text_size(theme.text_size(TextSize::Large))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.foreground)
                .child("Appearance"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme.metrics.pad * 0.25)
                .children(flavors),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme.metrics.pad * 0.5)
                .child(
                    div()
                        .text_size(theme.text_size(TextSize::Label))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.muted_foreground)
                        .child("Mode"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(theme.metrics.pad * 0.5)
                        .children(modes),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme.metrics.pad * 0.5)
                .child(
                    div()
                        .text_size(theme.text_size(TextSize::Label))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.muted_foreground)
                        .child("Rounding"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(theme.metrics.pad * 0.5)
                        .children(roundings),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme.metrics.pad * 0.5)
                .child(
                    div()
                        .text_size(theme.text_size(TextSize::Label))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.muted_foreground)
                        .child(format!("Font size: {:.0}", look.font)),
                )
                .child(
                    Slider::new("ui-font-size", look.font, 10.0, 24.0).on_change(
                        move |value, _, cx| {
                            let mut look = *cx.global::<Look>();
                            look.font = value;
                            look.activate(cx);
                        },
                    ),
                ),
        )
}

fn swatch(color: Hsla, radius: Pixels, border: Hsla) -> Div {
    div()
        .size(SWATCH_SIZE)
        .rounded(radius)
        .border_1()
        .border_color(border)
        .bg(color)
}

fn choice(
    id: impl Into<ElementId>,
    label: &'static str,
    selected: bool,
    theme: &Theme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (background, foreground) = if selected {
        (theme.primary, theme.primary_foreground)
    } else {
        (theme.muted, theme.foreground)
    };

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(theme.metrics.control_small)
        .px(theme.metrics.pad * 1.25)
        .rounded(theme.control_radius())
        .cursor_pointer()
        .bg(background)
        .text_size(theme.text_size(TextSize::Small))
        .font_weight(FontWeight::MEDIUM)
        .text_color(foreground)
        .hover({
            let hover = theme.table_hover;
            move |this| this.bg(hover)
        })
        .on_click(on_click)
        .child(label)
}
