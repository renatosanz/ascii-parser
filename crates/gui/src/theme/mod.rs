//! Design tokens and runtime theming for the GUI.
//!
//! Views read colours, spacing, radii and type sizes from [`Theme`] via
//! [`ActiveTheme::theme`] instead of hardcoding values.
#![allow(dead_code)] // tokens are consumed as the views migrate onto them

use std::{
    fs,
    path::PathBuf,
    sync::OnceLock,
    time::{Duration, Instant},
};

use gpui::{App, Global, Hsla, Pixels, Rgba, Task, Window, WindowAppearance, px, rgb, rgba};
use serde::{Deserialize, Serialize};

use crate::colorscheme::ColorScheme;

/// Translucent tint used for hairline borders and hover fills.
const HAIRLINE_ALPHA: f32 = 0.4;

/// Line height multiplier applied to every type-scale size.
pub const LINE_HEIGHT: f32 = 1.25;

/// Duration of the animated theme switch.
const FADE_DURATION: Duration = Duration::from_millis(320);

/// Frame interval used while a theme fade runs.
const FADE_FRAME: Duration = Duration::from_millis(16);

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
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

    pub const fn name(self) -> &'static str {
        match self {
            Rounding::Square => "Square",
            Rounding::Subtle => "Subtle",
            Rounding::Rounded => "Rounded",
            Rounding::Round => "Round",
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

/// One of the six bundled flavours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeFlavor {
    Gruvbox,
    CatppuccinLatte,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    CatppuccinMocha,
    Dracula,
}

impl ThemeFlavor {
    pub const ALL: [ThemeFlavor; 6] = [
        ThemeFlavor::Gruvbox,
        ThemeFlavor::CatppuccinLatte,
        ThemeFlavor::CatppuccinFrappe,
        ThemeFlavor::CatppuccinMacchiato,
        ThemeFlavor::CatppuccinMocha,
        ThemeFlavor::Dracula,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            ThemeFlavor::Gruvbox => "Gruvbox",
            ThemeFlavor::CatppuccinLatte => "Catppuccin Latte",
            ThemeFlavor::CatppuccinFrappe => "Catppuccin Frappé",
            ThemeFlavor::CatppuccinMacchiato => "Catppuccin Macchiato",
            ThemeFlavor::CatppuccinMocha => "Catppuccin Mocha",
            ThemeFlavor::Dracula => "Dracula",
        }
    }

    /// Mode each bundled flavour is designed for.
    pub const fn default_mode(self) -> ThemeMode {
        match self {
            ThemeFlavor::CatppuccinLatte => ThemeMode::Light,
            _ => ThemeMode::Dark,
        }
    }

    const fn index(self) -> usize {
        match self {
            ThemeFlavor::Gruvbox => 0,
            ThemeFlavor::CatppuccinLatte => 1,
            ThemeFlavor::CatppuccinFrappe => 2,
            ThemeFlavor::CatppuccinMacchiato => 3,
            ThemeFlavor::CatppuccinMocha => 4,
            ThemeFlavor::Dracula => 5,
        }
    }
}

impl Default for ThemeFlavor {
    fn default() -> Self {
        ThemeFlavor::Gruvbox
    }
}

/// Whether a flavour follows the OS appearance or is forced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark];

    pub const fn name(self) -> &'static str {
        match self {
            ThemeMode::System => "System",
            ThemeMode::Light => "Light",
            ThemeMode::Dark => "Dark",
        }
    }

    fn resolved(self, appearance: WindowAppearance) -> ThemeMode {
        match self {
            ThemeMode::System => match appearance {
                WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
                _ => ThemeMode::Light,
            },
            mode => mode,
        }
    }
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::System
    }
}

/// User's theme choice, persisted between runs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub flavor: ThemeFlavor,
    pub mode: ThemeMode,
    pub rounding: Rounding,
    pub font: f32,
}

impl Global for Look {}

impl Default for Look {
    fn default() -> Self {
        Self {
            flavor: ThemeFlavor::default(),
            mode: ThemeMode::default(),
            rounding: Rounding::default(),
            font: 14.0,
        }
    }
}

impl Look {
    /// Replace `System` with the current OS appearance.
    pub fn resolved(self, appearance: WindowAppearance) -> Self {
        Self {
            mode: self.mode.resolved(appearance),
            ..self
        }
    }

    /// Install a look without animating, used at startup.
    pub fn install(self, cx: &mut App) {
        let resolved = self.resolved(cx.window_appearance());
        let overrides = ThemeOverrides::for_flavor(resolved.flavor);
        cx.set_global(Theme::for_look(resolved, overrides));
        cx.set_global(self);
    }

    /// Animate to this look and persist it.
    pub fn activate(self, cx: &mut App) {
        let resolved = self.resolved(cx.window_appearance());
        let overrides = ThemeOverrides::for_flavor(resolved.flavor);
        Theme::fade(resolved, overrides, cx);
        cx.set_global(self);
        self.save();
    }

    /// Read the persisted look, falling back to the defaults.
    pub fn load() -> Self {
        settings_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Persist the look. Failures are logged, never fatal.
    pub fn save(self) {
        let Some(path) = settings_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            if let Err(err) = fs::create_dir_all(dir) {
                log::warn!("Could not create settings directory: {err}");
                return;
            }
        }
        match serde_json::to_string_pretty(&self) {
            Ok(text) => {
                if let Err(err) = fs::write(&path, text) {
                    log::warn!("Could not save settings: {err}");
                }
            }
            Err(err) => log::warn!("Could not serialise settings: {err}"),
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("ascii-parser").join("settings.json"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(PathBuf::from).map(|home| {
            home.join("Library")
                .join("Application Support")
                .join("ascii-parser")
                .join("settings.json")
        })
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|dir| dir.join("ascii-parser").join("settings.json"))
    }
}

/// Hex-string overrides laid over a base palette.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeOverrides {
    pub background: Option<String>,
    pub foreground: Option<String>,
    pub border: Option<String>,
    pub muted: Option<String>,
    pub secondary: Option<String>,
    pub secondary_hover: Option<String>,
    pub secondary_active: Option<String>,
    pub primary: Option<String>,
    pub primary_foreground: Option<String>,
    pub primary_hover: Option<String>,
    pub danger: Option<String>,
    pub danger_foreground: Option<String>,
    pub danger_hover: Option<String>,
    pub popover: Option<String>,
    pub popover_foreground: Option<String>,
    pub overlay: Option<String>,
    pub overlay_foreground: Option<String>,
    pub muted_foreground: Option<String>,
    pub selection: Option<String>,
    pub progress_bar: Option<String>,
    pub sidebar: Option<String>,
    pub sidebar_accent: Option<String>,
    pub sidebar_border: Option<String>,
    pub title_bar_border: Option<String>,
    pub table_head: Option<String>,
    pub table_head_foreground: Option<String>,
    pub table_row_border: Option<String>,
    pub table_hover: Option<String>,
    pub table_active: Option<String>,
    pub table_active_border: Option<String>,
    pub status_error: Option<String>,
    pub status_success: Option<String>,
    pub status_warning: Option<String>,
    pub status_info: Option<String>,
    pub radius: Option<f32>,
    pub font_size: Option<f32>,
}

impl ThemeOverrides {
    /// Bundled overrides for a flavour, parsed and validated once.
    pub fn for_flavor(flavor: ThemeFlavor) -> &'static Self {
        static CACHE: OnceLock<[ThemeOverrides; 6]> = OnceLock::new();
        let all = CACHE.get_or_init(|| {
            [
                load_overrides(include_str!("../../assets/themes/gruvbox.json")),
                load_overrides(include_str!("../../assets/themes/catppuccin-latte.json")),
                load_overrides(include_str!("../../assets/themes/catppuccin-frappe.json")),
                load_overrides(include_str!(
                    "../../assets/themes/catppuccin-macchiato.json"
                )),
                load_overrides(include_str!("../../assets/themes/catppuccin-mocha.json")),
                load_overrides(include_str!("../../assets/themes/dracula.json")),
            ]
        });
        &all[flavor.index()]
    }

    /// Reject malformed hex colours and impossible shape values.
    pub fn validate(&self) -> Result<(), String> {
        macro_rules! check_colors {
            ($($field:ident),+ $(,)?) => {
                $(
                    if let Some(value) = &self.$field {
                        parse_hex(value)
                            .map_err(|err| format!("{}: {err}", stringify!($field)))?;
                    }
                )+
            };
        }
        check_colors!(
            background,
            foreground,
            border,
            muted,
            secondary,
            secondary_hover,
            secondary_active,
            primary,
            primary_foreground,
            primary_hover,
            danger,
            danger_foreground,
            danger_hover,
            popover,
            popover_foreground,
            overlay,
            overlay_foreground,
            muted_foreground,
            selection,
            progress_bar,
            sidebar,
            sidebar_accent,
            sidebar_border,
            title_bar_border,
            table_head,
            table_head_foreground,
            table_row_border,
            table_hover,
            table_active,
            table_active_border,
            status_error,
            status_success,
            status_warning,
            status_info,
        );

        if self.radius.is_some_and(|radius| radius < 0.0) {
            return Err("radius must not be negative".into());
        }
        if self.font_size.is_some_and(|size| size <= 0.0) {
            return Err("font_size must be positive".into());
        }
        Ok(())
    }

    fn apply(&self, theme: &mut Theme) {
        macro_rules! apply_colors {
            ($($field:ident),+ $(,)?) => {
                $(
                    if let Some(value) = &self.$field {
                        if let Ok(color) = parse_hex(value) {
                            theme.$field = color;
                        }
                    }
                )+
            };
        }
        apply_colors!(
            background,
            foreground,
            border,
            muted,
            secondary,
            secondary_hover,
            secondary_active,
            primary,
            primary_foreground,
            primary_hover,
            danger,
            danger_foreground,
            danger_hover,
            popover,
            popover_foreground,
            overlay,
            overlay_foreground,
            muted_foreground,
            selection,
            progress_bar,
            sidebar,
            sidebar_accent,
            sidebar_border,
            title_bar_border,
            table_head,
            table_head_foreground,
            table_row_border,
            table_hover,
            table_active,
            table_active_border,
            status_error,
            status_success,
            status_warning,
            status_info,
        );

        if let Some(radius) = self.radius {
            theme.radius = px(radius.max(0.0));
        }
        if let Some(size) = self.font_size {
            if size > 0.0 {
                theme.font_size = px(size);
                theme.metrics = Metrics::new(theme.font_size);
            }
        }
    }
}

fn load_overrides(json: &str) -> ThemeOverrides {
    let overrides: ThemeOverrides =
        serde_json::from_str(json).expect("bundled theme file should parse");
    overrides
        .validate()
        .expect("bundled theme file should be valid");
    overrides
}

/// Parse `#rrggbb` or `#rrggbbaa`, rejecting everything else.
pub fn parse_hex(value: &str) -> Result<Hsla, String> {
    let hex = value.trim();
    let digits = hex
        .strip_prefix('#')
        .ok_or_else(|| format!("{value:?} is missing '#'"))?;
    if digits.len() != 6 && digits.len() != 8 {
        return Err(format!("{value:?} must be #rrggbb or #rrggbbaa"));
    }
    let raw =
        u32::from_str_radix(digits, 16).map_err(|_| format!("{value:?} is not hexadecimal"))?;
    Ok(if digits.len() == 6 {
        Hsla::from(rgb(raw))
    } else {
        Hsla::from(rgba(raw))
    })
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

    /// Radius for buttons and inputs: 60% of the container radius, which is
    /// [`Rounding::Subtle`] at the default [`Rounding::Rounded`] setting.
    pub fn control_radius(&self) -> Pixels {
        self.radius * 0.6
    }

    /// Install a look at startup.
    pub fn init(cx: &mut App, look: Look) {
        look.install(cx);
    }

    /// Build a full theme for a resolved look.
    pub fn for_look(look: Look, overrides: &ThemeOverrides) -> Self {
        let base = match look.mode {
            ThemeMode::Light => Self::base_light(),
            _ => Self::base_dark(),
        };
        let mut theme = base;
        overrides.apply(&mut theme);

        let font = look.font.clamp(10.0, 24.0);
        theme.radius = look.rounding.radius();
        theme.font_size = px(font);
        theme.metrics = Metrics::new(theme.font_size);
        theme.transparent = false;
        theme.opacity = 1.0;
        theme.lift_muted();
        theme
    }

    /// Animate from the current theme to `look`.
    pub fn fade(look: Look, overrides: &ThemeOverrides, cx: &mut App) {
        let from = cx.theme().clone();
        let to = Self::for_look(look, overrides);

        let task = cx.spawn(async move |cx| {
            let start = Instant::now();
            loop {
                let elapsed = start.elapsed().as_secs_f32();
                let progress = (elapsed / FADE_DURATION.as_secs_f32()).min(1.0);
                let frame = from.mixed(&to, ease_out(progress));
                cx.update(|cx| {
                    cx.set_global(frame);
                    cx.refresh_windows();
                });
                if progress >= 1.0 {
                    break;
                }
                cx.background_executor().timer(FADE_FRAME).await;
            }
        });

        cx.set_global(Transition { task: Some(task) });
    }

    /// Base light palette used when a flavour does not override a token.
    pub fn base_light() -> Self {
        let font_size = px(14.0);
        let border = token_alpha(ColorScheme::BorderSubtle, HAIRLINE_ALPHA);
        let surface_hover = token_alpha(ColorScheme::ColorGray200, HAIRLINE_ALPHA);

        Self {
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
        }
        .finished()
    }

    /// Neutral dark base palette used when a flavour does not override a token.
    pub fn base_dark() -> Self {
        let font_size = px(14.0);

        Self {
            background: color(0x111318),
            secondary: color(0x171a21),
            muted: color(0x1e222b),
            popover: color(0x171a21),
            sidebar: color(0x0b0d11),
            sidebar_accent: color(0x1b2233),
            table_head: color(0x1e222b),
            table_hover: color(0xffffff1a),
            table_active: color(0x5b8cff33),

            foreground: color(0xe6e9f0),
            muted_foreground: color(0xa2a8b6),
            popover_foreground: color(0xe6e9f0),
            overlay_foreground: color(0xffffff),
            table_head_foreground: color(0x9aa1b0),

            secondary_hover: color(0xffffff14),
            secondary_active: color(0xffffff24),
            primary: color(0x5b8cff),
            primary_hover: color(0x7aa2ff),
            primary_foreground: color(0x10131a),
            danger: color(0xff6b6b),
            danger_hover: color(0xff8585),
            danger_foreground: color(0x10131a),

            border: color(0xffffff40),
            sidebar_border: color(0xffffff26),
            title_bar_border: color(0xffffff26),
            table_row_border: color(0xffffff33),
            table_active_border: color(0x5b8cff),
            overlay: color(0x0000008c),
            selection: color(0x5b8cff33),
            progress_bar: color(0x5b8cff),

            status_error: color(0xff6b6b),
            status_success: color(0x5ed39a),
            status_warning: color(0xf0c05a),
            status_info: color(0x5b8cff),

            radius: Rounding::default().radius(),
            font_size,
            metrics: Metrics::new(font_size),

            transparent: false,
            opacity: 1.0,
        }
        .finished()
    }

    fn finished(mut self) -> Self {
        self.lift_muted();
        self
    }

    fn lift_muted(&mut self) {
        self.muted_foreground = readable_muted(
            self.muted_foreground,
            &[
                self.background,
                self.secondary,
                self.muted,
                self.popover,
                self.sidebar,
                self.table_head,
            ],
        );
    }

    /// Interpolate every colour token, adopting the target's shape tokens.
    pub fn mixed(&self, other: &Theme, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        macro_rules! mixed_color {
            ($($field:ident),+ $(,)?) => {
                Self {
                    $($field: mix_color(self.$field, other.$field, t),)+
                    radius: other.radius,
                    font_size: other.font_size,
                    metrics: other.metrics,
                    transparent: other.transparent,
                    opacity: lerp(self.opacity, other.opacity, t),
                }
            };
        }
        mixed_color!(
            background,
            secondary,
            muted,
            popover,
            sidebar,
            sidebar_accent,
            table_head,
            table_hover,
            table_active,
            foreground,
            muted_foreground,
            popover_foreground,
            overlay_foreground,
            table_head_foreground,
            secondary_hover,
            secondary_active,
            primary,
            primary_hover,
            primary_foreground,
            danger,
            danger_hover,
            danger_foreground,
            border,
            sidebar_border,
            title_bar_border,
            table_row_border,
            table_active_border,
            overlay,
            selection,
            progress_bar,
            status_error,
            status_success,
            status_warning,
            status_info,
        )
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::base_light()
    }
}

/// Keeps the in-flight fade alive; replacing it cancels the previous one.
struct Transition {
    #[allow(dead_code)] // dropping the task is the cancellation mechanism
    task: Option<Task<()>>,
}

impl Global for Transition {}

fn token(scheme: ColorScheme) -> Hsla {
    Hsla::from(rgb(u32::from(scheme)))
}

fn token_alpha(scheme: ColorScheme, alpha: f32) -> Hsla {
    token(scheme).opacity(alpha)
}

/// Six-digit values are opaque RGB; eight-digit values carry alpha.
fn color(value: u32) -> Hsla {
    if value > 0x00ff_ffff {
        Hsla::from(rgba(value))
    } else {
        Hsla::from(rgb(value))
    }
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

fn mix_color(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let from = Rgba::from(from);
    let to = Rgba::from(to);
    Hsla::from(Rgba {
        r: lerp(from.r, to.r, t),
        g: lerp(from.g, to.g, t),
        b: lerp(from.b, to.b, t),
        a: lerp(from.a, to.a, t),
    })
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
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

    fn theme_for(flavor: ThemeFlavor) -> Theme {
        Theme::for_look(
            Look {
                flavor,
                mode: flavor.default_mode(),
                ..Look::default()
            },
            ThemeOverrides::for_flavor(flavor),
        )
    }

    fn luminance(color: Hsla) -> f32 {
        relative_luminance(opaque(color))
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

    #[test]
    fn control_radius_tracks_the_rounding_scale() {
        let mut theme = Theme::default();
        theme.set_rounding(Rounding::Rounded);
        assert_eq!(theme.control_radius(), Rounding::Subtle.radius());

        theme.set_rounding(Rounding::Square);
        assert_eq!(theme.control_radius(), px(0.0));
    }

    #[test]
    fn every_flavor_parses_and_validates() {
        for flavor in ThemeFlavor::ALL {
            // Parsing happens once in `for_flavor`; validation is idempotent.
            ThemeOverrides::for_flavor(flavor)
                .validate()
                .unwrap_or_else(|err| panic!("{} is invalid: {err}", flavor.name()));
        }
    }

    #[test]
    fn flavor_files_round_trip() {
        for flavor in ThemeFlavor::ALL {
            let overrides = ThemeOverrides::for_flavor(flavor);
            let json = serde_json::to_string(overrides).expect("serialise overrides");
            let parsed: ThemeOverrides = serde_json::from_str(&json).expect("parse overrides");
            assert_eq!(*overrides, parsed);
        }
    }

    #[test]
    fn unknown_keys_are_ignored() {
        let json = r##"{"background": "#112233", "not_a_token": "#ffffff"}"##;
        let overrides: ThemeOverrides = serde_json::from_str(json).unwrap();
        assert_eq!(overrides.background.as_deref(), Some("#112233"));
        overrides.validate().unwrap();
    }

    #[test]
    fn invalid_hex_is_rejected() {
        let overrides = ThemeOverrides {
            background: Some("red".into()),
            ..ThemeOverrides::default()
        };
        assert!(overrides.validate().is_err());

        let overrides = ThemeOverrides {
            border: Some("#12345".into()),
            ..ThemeOverrides::default()
        };
        assert!(overrides.validate().is_err());
    }

    #[test]
    fn parse_hex_supports_alpha() {
        let opaque = parse_hex("#1e1e2e").unwrap();
        let alpha = parse_hex("#1e1e2e8c").unwrap();
        assert!((opaque.a - 1.0).abs() < f32::EPSILON);
        assert!((alpha.a - 140.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn every_flavor_keeps_muted_foreground_readable() {
        for flavor in ThemeFlavor::ALL {
            let theme = theme_for(flavor);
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
                    "{} muted text is unreadable",
                    flavor.name()
                );
            }
        }
    }

    #[test]
    fn flavor_surfaces_follow_palette_polarity() {
        for flavor in ThemeFlavor::ALL {
            let theme = theme_for(flavor);
            let background = luminance(theme.background);
            let secondary = luminance(theme.secondary);
            let muted = luminance(theme.muted);
            let sidebar = luminance(theme.sidebar);
            let popover = luminance(theme.popover);

            assert!(
                sidebar < background,
                "{} sidebar should be darkest",
                flavor.name()
            );

            match flavor {
                ThemeFlavor::Gruvbox => {
                    assert!(
                        background < secondary && secondary < muted,
                        "Gruvbox surfaces should get lighter"
                    );
                    assert!(
                        secondary <= popover && popover <= muted,
                        "Gruvbox popover should sit between secondary and muted"
                    );
                }
                ThemeFlavor::CatppuccinLatte => {
                    assert!(
                        background > secondary && secondary > muted,
                        "Latte surfaces should get darker"
                    );
                    assert!(
                        muted <= popover && popover <= secondary,
                        "Latte popover should sit between secondary and muted"
                    );
                }
                ThemeFlavor::Dracula => {
                    assert!(
                        secondary < background && background < muted,
                        "Dracula surfaces should follow darker/base/current-line"
                    );
                    assert!(
                        secondary <= popover && popover <= muted,
                        "Dracula popover should sit between secondary and muted"
                    );
                }
                _ => {
                    // Catppuccin's mantle is intentionally darker than base.
                    assert!(
                        secondary < background && background < muted,
                        "Catppuccin surfaces should follow mantle/base/surface0"
                    );
                    assert!(
                        secondary <= popover && popover <= muted,
                        "Catppuccin popover should sit between secondary and muted"
                    );
                }
            }
        }
    }

    #[test]
    fn mixed_adopts_target_shape_and_interpolates_colour() {
        let from = Theme::base_dark();
        let to = Theme::base_light();
        let mixed = from.mixed(&to, 0.5);

        assert_eq!(mixed.radius, to.radius);
        assert_eq!(mixed.font_size, to.font_size);
        assert_eq!(mixed.metrics, to.metrics);

        let from_color = Rgba::from(from.background);
        let to_color = Rgba::from(to.background);
        let blended = Rgba::from(mixed.background);
        assert!((blended.r - (from_color.r + to_color.r) / 2.0).abs() < 1e-4);
        assert!((blended.g - (from_color.g + to_color.g) / 2.0).abs() < 1e-4);
        assert!((blended.b - (from_color.b + to_color.b) / 2.0).abs() < 1e-4);
    }

    #[test]
    fn look_round_trips_through_json() {
        let look = Look {
            flavor: ThemeFlavor::CatppuccinMocha,
            mode: ThemeMode::Dark,
            rounding: Rounding::Round,
            font: 16.5,
        };
        let json = serde_json::to_string(&look).unwrap();
        let parsed: Look = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, look);
    }

    #[test]
    fn system_mode_resolves_from_appearance() {
        let look = Look::default();
        assert_eq!(look.resolved(WindowAppearance::Dark).mode, ThemeMode::Dark);
        assert_eq!(
            look.resolved(WindowAppearance::Light).mode,
            ThemeMode::Light
        );
    }

    #[test]
    fn look_font_is_clamped() {
        let look = Look {
            font: 99.0,
            ..Look::default()
        };
        let theme = Theme::for_look(look, ThemeOverrides::for_flavor(ThemeFlavor::Gruvbox));
        assert_eq!(theme.font_size, px(24.0));
    }

    #[test]
    fn settings_path_uses_platform_config_location() {
        // The exact path differs by OS; it must at least resolve on this machine.
        #[cfg(unix)]
        assert!(settings_path().is_some());
        #[cfg(windows)]
        assert!(settings_path().is_some());
    }

    #[test]
    fn bundled_theme_assets_exist() {
        for flavor in ThemeFlavor::ALL {
            let overrides = ThemeOverrides::for_flavor(flavor);
            assert!(
                overrides.background.is_some(),
                "{} should override background",
                flavor.name()
            );
            assert!(
                overrides.primary.is_some(),
                "{} should override primary",
                flavor.name()
            );
            assert!(
                overrides.foreground.is_some(),
                "{} should override foreground",
                flavor.name()
            );
        }
    }
}
