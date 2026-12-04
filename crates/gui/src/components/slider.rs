use std::{cell::Cell, rc::Rc};

use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::theme::ActiveTheme;

/// Height of the full slider row.
const ROW_HEIGHT: Pixels = px(16.0);
/// Thickness of the track.
const TRACK_HEIGHT: Pixels = px(4.0);
/// Vertical inset of the track inside the row.
const TRACK_TOP: Pixels = px(6.0);
/// Diameter of the drag handle.
const THUMB_SIZE: Pixels = px(16.0);
/// Half the thumb diameter, used to centre it on the track.
const THUMB_INSET: Pixels = px(8.0);
/// Thickness of the thumb ring.
const THUMB_BORDER: Pixels = px(2.0);

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    on_change: Option<Box<dyn Fn(f32, &mut Window, &mut App) + 'static>>,
    disabled: bool,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32, min: f32, max: f32) -> Self {
        Slider {
            id: id.into(),
            value,
            min,
            max,
            on_change: None,
            disabled: false,
        }
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let bounds_for_canvas = bounds.clone();
        let disabled = self.disabled;
        let on_change: Rc<Option<Box<dyn Fn(f32, &mut Window, &mut App)>>> =
            Rc::new(self.on_change);

        let min = self.min;
        let span = (self.max - self.min).max(f32::EPSILON);
        let fraction = ((self.value - min) / span).clamp(0.0, 1.0);

        let value_at = {
            let bounds = bounds.clone();
            let on_change = on_change.clone();
            move |position: Pixels, window: &mut Window, cx: &mut App| {
                let (Some(bounds), Some(on_change)) = (bounds.get(), on_change.as_ref()) else {
                    return;
                };
                let fraction = ((position - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
                on_change(min + fraction * span, window, cx);
            }
        };

        let on_down = {
            let value_at = value_at.clone();
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                if disabled {
                    return;
                }
                value_at(event.position.x, window, cx)
            }
        };

        let on_move = {
            let value_at = value_at.clone();
            move |event: &MouseMoveEvent, window: &mut Window, cx: &mut App| {
                if disabled {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left) {
                    value_at(event.position.x, window, cx)
                }
            }
        };

        div()
            .id(self.id)
            .relative()
            .h(ROW_HEIGHT)
            .w_full()
            .when(disabled, |this| this.opacity(0.5))
            .child(
                canvas(
                    move |bounds, _, _| bounds_for_canvas.set(Some(bounds)),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .top(TRACK_TOP)
                    .left_0()
                    .h(TRACK_HEIGHT)
                    .w_full()
                    .rounded_full()
                    .bg(theme.border),
            )
            .child(
                div()
                    .absolute()
                    .top(TRACK_TOP)
                    .left_0()
                    .h(TRACK_HEIGHT)
                    .w(relative(fraction))
                    .rounded_full()
                    .bg(theme.primary),
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(relative(fraction))
                    .ml(-THUMB_INSET)
                    .size(THUMB_SIZE)
                    .rounded_full()
                    .border(THUMB_BORDER)
                    .border_color(theme.secondary)
                    .bg(theme.primary),
            )
            .on_mouse_down(MouseButton::Left, on_down)
            // shortcut: drag tracking stops when the pointer leaves the track
            .on_mouse_move(on_move)
    }
}
