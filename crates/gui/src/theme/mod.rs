//! Design tokens for the GUI.
//!
//! Views read colours, spacing, radii and type sizes from [`Theme`] via
//! [`ActiveTheme::theme`] instead of hardcoding values.
#![allow(dead_code)] // tokens are consumed as the views migrate onto them

use gpui::{App, Global, Hsla, Pixels, Rgba, Window, px, rgb};

use crate::colorscheme::ColorScheme;

/// Translucent tint used for hairline borders and hover fills.
const HAIRLINE_ALPHA: f32 = 0.4;

/// Line height multiplier applied to every type-scale size.
pub const LINE_HEIGHT: f32 = 1.25;

/// Global design tokens.
#[derive(Debug, Clone)]
pub struct Theme {
    // surfaces
    pub background: Hsla,
    pub secondary: Hsla,
    pub muted: Hsla,
    pub popover: Hsla,
    pub sidebar: Hsla,
    pub sidebar_accent: Hsla,
    pub table_head: Hsla,
    pub table_hover: Hsla,
    pub table_active: Hsla,

    // text
    pub foreground: Hsla,
    pub muted_foreground: Hsla,
    pub popover_foreground: Hsla,
    pub overlay_foreground: Hsla,
    pub table_head_foreground: Hsla,

    // interactive fills
    pub secondary_hover: Hsla,
    pub secondary_active: Hsla,
    pub primary: Hsla,
    pub primary_hover: Hsla,
    pub primary_foreground: Hsla,
    pub danger: Hsla,
    pub danger_hover: Hsla,
    pub danger_foreground: Hsla,

    // lines and overlays
    pub border: Hsla,
    pub sidebar_border: Hsla,
    pub title_bar_border: Hsla,
    pub table_row_border: Hsla,
    pub table_active_border: Hsla,
    pub overlay: Hsla,
    pub selection: Hsla,
    pub progress_bar: Hsla,

    // status hues
    pub status_error: Hsla,
    pub status_success: Hsla,
    pub status_warning: Hsla,
    pub status_info: Hsla,

    // shape
    pub radius: Pixels,
    pub font_size: Pixels,
    pub metrics: Metrics,

    // window dressing
    pub transparent: bool,
    pub opacity: f32,
}

impl Global for Theme {}

/// Read the active theme from any GPUI context.
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

/// Spacing and sizing tokens, scaled from the base font size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Standard internal padding unit.
    pub pad: Pixels,
    /// Page side insets.
    pub inset: Pixels,
    /// Buttons and chips.
    pub control: Pixels,
    /// Icon buttons and tags.
    pub control_small: Pixels,
    /// Inputs.
    pub field: Pixels,
    /// Window title bar.
    pub title_bar: Pixels,
    /// Rich list rows.
    pub list_row: Pixels,
    /// Table rows before density is applied.
    pub table_row: Pixels,
    /// Row cover art.
    pub table_thumb: Pixels,
    /// Maximum content width, centered.
    pub page: Pixels,
}

impl Metrics {
    /// Font size the token table is defined against.
    pub const BASE_FONT_SIZE: f32 = 14.0;

    /// Build metrics scaled from `font_size`.
    pub fn new(font_size: Pixels) -> Self {
        let scale = f32::from(font_size) / Self::BASE_FONT_SIZE;
        let token = |value: f32| px(value * scale);
        Self {
            pad: token(8.0),
            inset: token(24.0),
            control: token(32.0),
            control_small: token(26.0),
            field: token(36.0),
            title_bar: token(36.0),
            list_row: token(52.0),
            table_row: token(42.0),
            table_thumb: token(36.0),
            page: token(1280.0),
        }
    }

    /// A table row height for a density multiplier (1.0, 1.1 or 1.2).
    pub fn table_row_with_density(&self, density: f32) -> Pixels {
        self.table_row * density.clamp(1.0, 1.2)
    }
}

/// User-selectable corner rounding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Square,
    Subtle,
    Rounded,
    Round,
}

impl Rounding {
    pub const ALL: [Rounding; 4] = [
        Rounding::Square,
        Rounding::Subtle,
        Rounding::Rounded,
        Rounding::Round,
    ];

    /// Radius in pixels before display snapping.
    pub const fn radius(self) -> Pixels {
        match self {
            Rounding::Square => px(0.0),
            Rounding::Subtle => px(6.0),
            Rounding::Rounded => px(10.0),
            Rounding::Round => px(20.0),
        }
    }
}

impl Default for Rounding {
    fn default() -> Self {
        Rounding::Rounded
    }
}

/// Type-scale steps, expressed as multipliers on [`Theme::font_size`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSize {
    Tiny,
    Small,
    Label,
    Body,
    Heading,
    Large,
    Title,
    Display,
}

impl TextSize {
    pub const ALL: [TextSize; 8] = [
        TextSize::Tiny,
        TextSize::Small,
        TextSize::Label,
        TextSize::Body,
        TextSize::Heading,
        TextSize::Large,
        TextSize::Title,
        TextSize::Display,
    ];

    pub const fn multiplier(self) -> f32 {
        match self {
            TextSize::Tiny => 0.77,
            TextSize::Small => 0.85,
            TextSize::Label => 0.92,
            TextSize::Body => 1.0,
            TextSize::Heading => 1.15,
            TextSize::Large => 1.38,
            TextSize::Title => 1.69,
            TextSize::Display => 2.15,
        }
    }

    pub const fn line_height(self) -> f32 {
        self.multiplier() * LINE_HEIGHT
    }
}

impl Theme {
    /// Font size for a type-scale step.
    pub fn text_size(&self, size: TextSize) -> Pixels {
        px(f32::from(self.font_size) * size.multiplier())
    }

    /// Line height for a type-scale step.
    pub fn line_height(&self, size: TextSize) -> Pixels {
        px(f32::from(self.font_size) * size.line_height())
    }

    /// Replace the rounding scale.
    pub fn set_rounding(&mut self, rounding: Rounding) {
        self.radius = rounding.radius();
    }
}

impl Default for Theme {
    fn default() -> Self {
        let font_size = px(14.0);
        let border = token_alpha(ColorScheme::BorderSubtle, HAIRLINE_ALPHA);
        let surface_hover = token_alpha(ColorScheme::ColorGray200, HAIRLINE_ALPHA);

        let mut theme = Self {
            background: token(ColorScheme::BgApp),
            secondary: token(ColorScheme::BgSurface),
            muted: token(ColorScheme::BgSurfaceHover),
            popover: token(ColorScheme::BgSurface),
            sidebar: token(ColorScheme::BgSurface),
            sidebar_accent: token(ColorScheme::BgBrandSubtle),
            table_head: token(ColorScheme::BgSurfaceHover),
            table_hover: surface_hover,
            table_active: token(ColorScheme::BgBrandSubtle),

            foreground: token(ColorScheme::TextPrimary),
            muted_foreground: token(ColorScheme::TextSecondary),
            popover_foreground: token(ColorScheme::TextPrimary),
            overlay_foreground: token(ColorScheme::TextOnBrand),
            table_head_foreground: token(ColorScheme::TextSecondary),

            secondary_hover: token(ColorScheme::ColorGray100),
            secondary_active: token(ColorScheme::ColorGray200),
            primary: token(ColorScheme::BgBrand),
            primary_hover: token(ColorScheme::BgBrandHover),
            primary_foreground: token(ColorScheme::TextOnBrand),
            danger: token(ColorScheme::ColorErrorText),
            danger_hover: token(ColorScheme::ColorErrorText),
            danger_foreground: token(ColorScheme::ColorWhite),

            border,
            sidebar_border: border,
            title_bar_border: border,
            table_row_border: border,
            table_active_border: token_alpha(ColorScheme::BorderBrand, HAIRLINE_ALPHA),
            overlay: token_alpha(ColorScheme::TextPrimary, HAIRLINE_ALPHA),
            selection: token(ColorScheme::BgBrandSubtle),
            progress_bar: token(ColorScheme::BgBrand),

            status_error: token(ColorScheme::ColorErrorText),
            status_success: token(ColorScheme::ColorSuccessText),
            status_warning: token(ColorScheme::ColorWarningText),
            status_info: token(ColorScheme::ColorInfoText),

            radius: Rounding::default().radius(),
            font_size,
            metrics: Metrics::new(font_size),

            transparent: false,
            opacity: 1.0,
        };

        theme.muted_foreground = readable_muted(
            theme.muted_foreground,
            &[
                theme.background,
                theme.secondary,
                theme.muted,
                theme.popover,
                theme.sidebar,
                theme.table_head,
            ],
        );
        theme
    }
}

fn token(scheme: ColorScheme) -> Hsla {
    Hsla::from(rgb(u32::from(scheme)))
}

fn token_alpha(scheme: ColorScheme, alpha: f32) -> Hsla {
    token(scheme).opacity(alpha)
}

/// Round to device pixels so borders and radii stay crisp.
pub fn snapped(value: Pixels, window: &Window) -> Pixels {
    snapped_at(value, window.scale_factor())
}

/// Concentric inner radius for a 1px hairline-bordered child.
pub fn tucked(outer_radius: Pixels, window: &Window) -> Pixels {
    tucked_at(outer_radius, window.scale_factor())
}

fn snapped_at(value: Pixels, scale_factor: f32) -> Pixels {
    let device = (f32::from(value) * scale_factor).round();
    px(device / scale_factor)
}

fn tucked_at(outer_radius: Pixels, scale_factor: f32) -> Pixels {
    // 0.25rem at the default rem size, plus the 1px border.
    let inset = snapped_at(px(4.0), scale_factor) + snapped_at(px(1.0), scale_factor);
    px((f32::from(outer_radius) - f32::from(inset)).max(0.0))
}

/// Raise `muted` until every surface meets WCAG 4.5:1.
fn readable_muted(muted: Hsla, surfaces: &[Hsla]) -> Hsla {
    const MIN_CONTRAST: f32 = 4.5;

    let passes = |candidate: Hsla| {
        surfaces.iter().all(|surface| {
            let surface = opaque(*surface);
            contrast_ratio(composite(candidate, surface), surface) >= MIN_CONTRAST
        })
    };

    if passes(muted) {
        return muted;
    }

    let average_lightness = surfaces
        .iter()
        .map(|surface| relative_luminance(opaque(*surface)))
        .sum::<f32>()
        / surfaces.len().max(1) as f32;
    let step = if average_lightness > 0.5 { -0.01 } else { 0.01 };

    let mut candidate = muted;
    while !passes(candidate) && (0.0..=1.0).contains(&(candidate.l + step)) {
        candidate.l += step;
    }
    candidate
}

fn opaque(color: Hsla) -> Rgba {
    let mut rgba = Rgba::from(color);
    rgba.a = 1.0;
    rgba
}

/// Flatten a translucent foreground over an opaque surface.
fn composite(foreground: Hsla, surface: Rgba) -> Rgba {
    surface.blend(foreground.into())
}

fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let a = relative_luminance(a);
    let b = relative_luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn relative_luminance(color: Rgba) -> f32 {
    let channel = |value: f32| {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::hsla;

    fn contrast(foreground: Hsla, background: Hsla) -> f32 {
        let background = opaque(background);
        contrast_ratio(composite(foreground, background), background)
    }

    #[test]
    fn muted_foreground_meets_contrast_on_every_surface() {
        let theme = Theme::default();
        for surface in [
            theme.background,
            theme.secondary,
            theme.muted,
            theme.popover,
            theme.sidebar,
            theme.table_head,
        ] {
            assert!(
                contrast(theme.muted_foreground, surface) >= 4.5,
                "muted text should meet WCAG 4.5:1"
            );
        }
    }

    #[test]
    fn readable_muted_lifts_text_on_dark_surfaces() {
        let background = hsla(0.0, 0.0, 0.1, 1.0);
        let muted = hsla(0.0, 0.0, 0.45, 1.0);
        let fixed = readable_muted(muted, &[background]);
        assert!(contrast(fixed, background) >= 4.5);
        assert!(fixed.l > muted.l);
    }

    #[test]
    fn metrics_scale_with_font_size() {
        let base = Metrics::new(px(14.0));
        assert_eq!(base.pad, px(8.0));
        assert_eq!(base.page, px(1280.0));

        let double = Metrics::new(px(28.0));
        assert_eq!(double.pad, px(16.0));
        assert_eq!(double.page, px(2560.0));
    }

    #[test]
    fn table_row_density_is_clamped() {
        let metrics = Metrics::new(px(14.0));
        assert_eq!(metrics.table_row_with_density(1.1), px(46.2));
        assert_eq!(metrics.table_row_with_density(3.0), px(50.4));
    }

    #[test]
    fn type_scale_uses_line_height() {
        let theme = Theme::default();
        assert_eq!(theme.text_size(TextSize::Body), px(14.0));
        assert_eq!(theme.line_height(TextSize::Body), px(17.5));
        assert!((f32::from(theme.text_size(TextSize::Display)) - 30.1).abs() < 1e-4);
    }

    #[test]
    fn snapping_rounds_to_device_pixels() {
        assert_eq!(snapped_at(px(10.3), 2.0), px(10.5));
        assert_eq!(snapped_at(px(10.2), 1.0), px(10.0));
    }

    #[test]
    fn tucked_radius_stays_concentric() {
        assert_eq!(tucked_at(px(10.0), 2.0), px(5.0));
        assert_eq!(tucked_at(px(2.0), 1.0), px(0.0));
    }

    #[test]
    fn rounding_scale_matches_tokens() {
        assert_eq!(Rounding::Square.radius(), px(0.0));
        assert_eq!(Rounding::Subtle.radius(), px(6.0));
        assert_eq!(Rounding::Rounded.radius(), px(10.0));
        assert_eq!(Rounding::Round.radius(), px(20.0));
    }
}
