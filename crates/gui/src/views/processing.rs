use base::{BrightnessFn, ColoringFn, FontsMono, ParsingGradient};
use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::{
    components::{Button, Dropdown, IconButton, Label, Slider},
    state::State,
    theme::{ActiveTheme, TextSize, Theme},
    views::image_preview,
};

const OPEN_FOLDER: &[u8] = include_bytes!("../../assets/svg/open_folder.svg");

/// Fixed width of the settings column when the preview is visible.
const SETTINGS_WIDTH: Pixels = px(240.0);

pub fn render(state: &State, window: &mut Window, cx: &mut Context<State>) -> impl IntoElement {
    let theme = cx.theme().clone();
    let ui_disabled = state.config.image_path.is_none();

    let entity = cx.entity();

    let font_options: Vec<SharedString> = FontsMono::ALL
        .iter()
        .map(|font| font.name().into())
        .collect();
    let gradient_options: Vec<SharedString> = ParsingGradient::ALL
        .iter()
        .map(|value| format!("{value:?}").into())
        .collect();
    let coloring_options: Vec<SharedString> = ColoringFn::ALL
        .iter()
        .map(|value| format!("{value:?}").into())
        .collect();
    let brightness_options: Vec<SharedString> = BrightnessFn::ALL
        .iter()
        .map(|value| format!("{value:?}").into())
        .collect();

    let max_size = state.config.max_size;
    let font_size = state.config.font_size;
    let padding_x = state.config.padding_x;
    let padding_y = state.config.padding_y;
    let font = state.config.font;
    let gradient = state.config.gradient;
    let coloring = state.config.coloring;
    let brightness = state.config.brightness;
    let output_png = state.config.output_png.clone().unwrap_or_default();
    let output_txt = state.config.output_txt.clone().unwrap_or_default();
    let status = state.config.status.clone();

    div()
        .flex()
        .flex_row_reverse()
        .size_full()
        .min_h_0()
        .gap(theme.metrics.pad * 2.0)
        .when(state.live_render, |this| {
            this.child(
                div()
                    .id("image_views_section")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .gap(theme.metrics.pad * 1.5)
                    .overflow_y_scroll()
                    .child(image_preview::render(
                        "original",
                        "Original",
                        state.config.image_path.clone(),
                        state.original_view,
                        true,
                        entity.clone(),
                        window,
                        cx,
                    ))
                    .child(image_preview::render(
                        "rendered",
                        "Rendered",
                        state.preview_png.clone(),
                        state.rendered_view,
                        false,
                        entity.clone(),
                        window,
                        cx,
                    )),
            )
        })
        .child(
            div()
                .id("config_section")
                .flex()
                .flex_col()
                .flex_shrink_0()
                .when(state.live_render, |this| this.w(SETTINGS_WIDTH))
                .when(!state.live_render, |this| this.flex_1())
                .gap(theme.metrics.pad * 1.5)
                .h_full()
                .min_h_0()
                .child(
                    div()
                        .text_size(theme.text_size(TextSize::Title))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.foreground)
                        .child("Settings"),
                )
                .child(
                    div()
                        .id("controls")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .gap(theme.metrics.pad * 1.5)
                        .child(super::appearance::render(cx))
                        .child(
                            div()
                                .p(theme.metrics.pad * 2.0)
                                .border_1()
                                .flex()
                                .flex_col()
                                .flex_shrink_0()
                                .border_color(theme.border)
                                .bg(theme.secondary)
                                .rounded(theme.radius)
                                .gap(theme.metrics.pad * 1.5)
                                .child(field(
                                    &theme,
                                    format!("Max side size: {max_size:.0}"),
                                    Slider::new("max-size", max_size, 50., 400.)
                                        .disabled(ui_disabled)
                                        .on_change({
                                            let entity = entity.clone();
                                            move |value, _, cx| {
                                                entity.update(cx, |state, cx| {
                                                    state.config.max_size = value;
                                                    state.request_live_preview(cx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                ))
                                .child(field(
                                    &theme,
                                    format!("Font size: {font_size:.0}"),
                                    Slider::new("font-size", font_size, 5., 30.)
                                        .disabled(ui_disabled)
                                        .on_change({
                                            let entity = entity.clone();
                                            move |value, _, cx| {
                                                entity.update(cx, |state, cx| {
                                                    state.config.font_size = value;
                                                    state.request_live_preview(cx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                ))
                                .child(field(
                                    &theme,
                                    format!("Padding X: {padding_x:.0}"),
                                    Slider::new("padding-x", padding_x, 0., 30.)
                                        .disabled(ui_disabled)
                                        .on_change({
                                            let entity = entity.clone();
                                            move |value, _, cx| {
                                                entity.update(cx, |state, cx| {
                                                    state.config.padding_x = value;
                                                    state.request_live_preview(cx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                ))
                                .child(field(
                                    &theme,
                                    format!("Padding Y: {padding_y:.0}"),
                                    Slider::new("padding-y", padding_y, 0., 30.)
                                        .disabled(ui_disabled)
                                        .on_change({
                                            let entity = entity.clone();
                                            move |value, _, cx| {
                                                entity.update(cx, |state, cx| {
                                                    state.config.padding_y = value;
                                                    state.request_live_preview(cx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                ))
                                .child(field(
                                    &theme,
                                    "Font",
                                    Dropdown::new("font", font.name(), font_options)
                                        .disabled(ui_disabled)
                                        .on_change({
                                            let entity = entity.clone();
                                            move |picked, _, cx| {
                                                let Some(font) = FontsMono::ALL
                                                    .iter()
                                                    .copied()
                                                    .find(|font| font.name() == picked.as_str())
                                                else {
                                                    return;
                                                };
                                                entity.update(cx, |state, cx| {
                                                    state.config.font = font;
                                                    state.request_live_preview(cx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                ))
                                .child(field(
                                    &theme,
                                    "Gradient",
                                    Dropdown::new(
                                        "gradient",
                                        format!("{gradient:?}"),
                                        gradient_options,
                                    )
                                    .disabled(ui_disabled)
                                    .on_change({
                                        let entity = entity.clone();
                                        move |picked, _, cx| {
                                            let Some(gradient) =
                                                ParsingGradient::ALL.iter().copied().find(
                                                    |value| format!("{value:?}") == picked.as_str(),
                                                )
                                            else {
                                                return;
                                            };
                                            entity.update(cx, |state, cx| {
                                                state.config.gradient = gradient;
                                                state.request_live_preview(cx);
                                                cx.notify();
                                            });
                                        }
                                    }),
                                ))
                                .child(field(
                                    &theme,
                                    "Coloring",
                                    Dropdown::new(
                                        "coloring",
                                        format!("{coloring:?}"),
                                        coloring_options,
                                    )
                                    .disabled(ui_disabled)
                                    .on_change({
                                        let entity = entity.clone();
                                        move |picked, _, cx| {
                                            let Some(coloring) =
                                                ColoringFn::ALL.iter().copied().find(|value| {
                                                    format!("{value:?}") == picked.as_str()
                                                })
                                            else {
                                                return;
                                            };
                                            entity.update(cx, |state, cx| {
                                                state.config.coloring = coloring;
                                                state.request_live_preview(cx);
                                                cx.notify();
                                            });
                                        }
                                    }),
                                ))
                                .child(field(
                                    &theme,
                                    "Brightness",
                                    Dropdown::new(
                                        "brightness",
                                        format!("{brightness:?}"),
                                        brightness_options,
                                    )
                                    .disabled(ui_disabled)
                                    .on_change({
                                        let entity = entity.clone();
                                        move |picked, _, cx| {
                                            let Some(brightness) =
                                                BrightnessFn::ALL.iter().copied().find(|value| {
                                                    format!("{value:?}") == picked.as_str()
                                                })
                                            else {
                                                return;
                                            };
                                            entity.update(cx, |state, cx| {
                                                state.config.brightness = brightness;
                                                state.request_live_preview(cx);
                                                cx.notify();
                                            });
                                        }
                                    }),
                                ))
                                .child(field(
                                    &theme,
                                    "Output PNG",
                                    div()
                                        .flex()
                                        .gap(theme.metrics.pad * 0.5)
                                        .w_full()
                                        .child(display_path(&theme, &output_png, "Select a folder"))
                                        .child(
                                            IconButton::new("output-png-dir", OPEN_FOLDER)
                                                .disabled(ui_disabled)
                                                .on_click(
                                                    cx.listener(
                                                        State::handle_select_output_png_dir,
                                                    ),
                                                ),
                                        ),
                                ))
                                .child(field(
                                    &theme,
                                    "Output TXT",
                                    div()
                                        .flex()
                                        .gap(theme.metrics.pad * 0.5)
                                        .w_full()
                                        .child(display_path(&theme, &output_txt, "Disabled"))
                                        .child(
                                            IconButton::new("output-txt-dir", OPEN_FOLDER)
                                                .disabled(ui_disabled)
                                                .on_click(
                                                    cx.listener(
                                                        State::handle_select_output_txt_dir,
                                                    ),
                                                ),
                                        ),
                                )),
                        ),
                )
                .child(
                    div()
                        .p(theme.metrics.pad * 2.0)
                        .border_1()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .gap(theme.metrics.pad)
                        .border_color(theme.border)
                        .bg(theme.secondary)
                        .rounded(theme.radius)
                        .child(
                            Button::new(
                                "start",
                                if state.live_render { "Save" } else { "Start" }.into(),
                            )
                            .on_click(cx.listener(State::handle_start))
                            .disabled(ui_disabled),
                        )
                        .when_some(status, |this, (message, is_error)| {
                            let color = if is_error {
                                theme.status_error
                            } else {
                                theme.status_success
                            };
                            this.child(
                                div()
                                    .text_size(theme.text_size(TextSize::Small))
                                    .text_color(color)
                                    .child(message),
                            )
                        }),
                ),
        )
}

fn display_path(theme: &Theme, path: &str, empty_label: &'static str) -> Div {
    let empty = path.is_empty();
    div()
        .flex()
        .items_center()
        .h(theme.metrics.field)
        .flex_1()
        .min_w_0()
        .text_size(theme.text_size(TextSize::Small))
        .text_color(if empty {
            theme.muted_foreground
        } else {
            theme.foreground
        })
        .child(
            div()
                .w_full()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis_middle()
                .child(if empty {
                    empty_label.to_string()
                } else {
                    short_path(path)
                }),
        )
}

pub(crate) fn short_path(path: &str) -> String {
    collapse_home(path, home_dir().as_deref())
}

fn home_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from)
}

fn collapse_home(path: &str, home: Option<&std::path::Path>) -> String {
    let Some(home) = home else {
        return path.to_string();
    };
    let path = std::path::Path::new(path);
    match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => std::path::Path::new("~")
            .join(rest)
            .to_string_lossy()
            .into_owned(),
        Err(_) => path.to_string_lossy().into_owned(),
    }
}

fn field(theme: &Theme, label: impl Into<SharedString>, control: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(theme.metrics.pad * 0.5)
        .child(Label::new(label))
        .child(control)
}

#[cfg(test)]
mod tests {
    use super::collapse_home;
    use std::path::Path;

    #[test]
    fn collapse_home_to_tilde() {
        let home = Path::new("home").join("renato");
        let inside = home.join("img").join("out.txt");
        let outside = Path::new("tmp").join("out.txt");
        let sibling = Path::new("home").join("renato2").join("out.txt");
        let collapsed = Path::new("~")
            .join("img")
            .join("out.txt")
            .to_string_lossy()
            .into_owned();

        assert_eq!(
            collapse_home(&inside.to_string_lossy(), Some(&home)),
            collapsed
        );
        assert_eq!(collapse_home(&home.to_string_lossy(), Some(&home)), "~");
        assert_eq!(
            collapse_home(&outside.to_string_lossy(), Some(&home)),
            outside.to_string_lossy()
        );
        assert_eq!(
            collapse_home(&sibling.to_string_lossy(), Some(&home)),
            sibling.to_string_lossy()
        );
    }
}
