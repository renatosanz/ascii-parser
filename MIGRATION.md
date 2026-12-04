# Migration to Sonora's GPUI fork

Tracking document for moving the GUI from Zed's `gpui` to
[`sonorahq/gpui`](https://github.com/sonorahq/gpui), then restyling it with
Sonora's design system.

Pinned fork revision: `7975424ce706366d51f3c93e9212fdcb243f9a61`.

## Phase 1 inventory (before the swap)

### Where `gpui` comes from

All three GPUI crates in `crates/gui/Cargo.toml` were git dependencies on
`https://github.com/zed-industries/zed`, with no branch or rev pinned:

- `gpui`
- `gpui_platform` (features `font-kit`, `wayland`, `x11`)
- `gpui_macros`

`Cargo.lock` resolved them to Zed commit
`56a157e5b01b62afd5c50a014ed15b379de8dfd6` (`gpui` v0.2.2).

### Other crates depending on GPUI

`cargo tree -i gpui` showed only the workspace's own `gui` crate and the
platform crates that ship inside the same Zed repository:

- `gpui_platform`, `gpui_linux`, `gpui_wgpu`

There is no `gpui-component`, Zed `ui`, `theme`, `settings`, `reqwest_client`
or `http_client` dependency, so no second GPUI can be pulled in and no
`[patch]` section is needed.

### Bootstrap and edition

- `crates/gui/src/main.rs` already boots through
  `gpui_platform::application().run(...)`, matching the fork's API.
- `crates/gui` already uses edition 2024.
- Toolchain was `stable`; the fork requires Rust 1.100.0.

## Phase 1 changes

- Pinned Rust 1.100.0 in `rust-toolchain.toml`.
- Pointed `gpui`, `gpui_platform` and `gpui_macros` at the fork at the pinned
  revision.
- Removed the Zed git source from `Cargo.lock` with `cargo update -p gpui`.
- No application behaviour changed.

### Verification

Run on Linux with Rust 1.100.0:

- `cargo check --workspace` — passes.
- `cargo clippy --workspace --all-targets` — no errors (warnings only).
- `cargo test --workspace` — passes. The four image tests that need
  `bic.jpg`/`bg1.jpg` skip when those gitignored fixtures are absent.
- `cargo tree -i gpui` reports one `gpui`, from `sonorahq/gpui` at the pinned
  rev, and `Cargo.lock` has no remaining `zed-industries/zed` source.
- The GUI launches and the processing screen is unchanged (screenshot compared
  against the pre-migration layout).

## Phase 2 — design tokens

New module `crates/gui/src/theme/mod.rs`:

- `Theme` holds the surface, text, interactive-fill, line, overlay and status
  colour tokens, plus `radius`, `font_size`, `metrics`, `transparent` and
  `opacity`. It is installed as a GPUI global in `main.rs`, so views read it
  with `cx.theme()` through the `ActiveTheme` trait.
- `Metrics` scales the spacing table (pad 8, inset 24, control 32, control_small
  26, field 36, title_bar 36, list_row 52, table_row 42, table_thumb 36, page
  1280) from a 14 px base font. `table_row_with_density` applies the
  1.0/1.1/1.2 row-density multiplier.
- `TextSize` is the type scale (0.77, 0.85, 0.92, 1.0, 1.15, 1.38, 1.69, 2.15)
  with a 1.25 line-height. `Rounding` maps Square/Subtle/Rounded/Round to
  0/6/10/20 px and is stored in `Theme::radius`.
- `snapped` rounds to device pixels; `tucked` keeps a child radius concentric
  inside a 1 px border.
- Hairline borders and hover fills use the 40% alpha rule.
- `muted_foreground` is raised until it meets WCAG 4.5:1 on every opaque
  surface in the default theme.

The default theme is built from the existing `ColorScheme` palette, so nothing
looks different yet; views move onto the tokens in later phases.

### Verification

- `cargo fmt`, `cargo check --workspace`, `cargo clippy --workspace
  --all-targets` and `cargo test --workspace` pass.
- Eight new token tests cover contrast, metrics scaling, row density, type
  scale, device-pixel snapping, tucked radii and the rounding scale.
- The GUI still launches and renders the processing screen as before.

## Phase 3 — theme files and switcher

### Theme files

`crates/gui/assets/themes/` holds six embedded JSON override files:
`gruvbox.json`, `catppuccin-latte.json`, `catppuccin-frappe.json`,
`catppuccin-macchiato.json`, `catppuccin-mocha.json` and `dracula.json`.

`ThemeOverrides` mirrors every colour token plus `radius` and `font_size`.
Colours are `#rrggbb` or `#rrggbbaa`; `validate` rejects any other shape, and
unknown JSON keys are ignored by serde. Overrides are parsed once per flavour
and validated at startup. Application order is base palette (dark, or light
for Latte) → overrides → look radius/font/metrics → contrast lift for muted
text.

The Catppuccin files keep the upstream palette relationships: `secondary` is
mantle, which is deliberately darker than `base`. Dracula uses the same
darker-secondary order (`#21222c` beneath `#282a36`, with `#44475a` as the
raised current-line surface). The polarity test checks each palette's intended
order, while Gruvbox and Latte use the lighter/darker elevation order described
in the design rules.

### Runtime model

- `ThemeFlavor` — Gruvbox, Dracula plus the four Catppuccin flavours.
- `ThemeMode` — System / Light / Dark; System resolves through
  `cx.window_appearance()`.
- `Look { flavor, mode, rounding, font }` is stored as a GPUI global and
  persisted as JSON in the platform config directory:
  `%APPDATA%` on Windows, `~/Library/Application Support` on macOS and
  `$XDG_CONFIG_HOME`/`~/.config` on Linux.
- `Theme::init` installs the persisted look at startup; `Look::activate`
  saves changes and starts a fade.
- `Theme::fade` interpolates every colour in RGBA over 320 ms with a cubic
  ease-out at roughly 60 fps, adopts the target radius/font/metrics on the
  first frame, and stores its task in a `Transition` global so a new switch
  cancels the previous one.

### Picker

An Appearance card sits at the top of the settings column. It lists the six
flavours with background/primary/foreground swatches, a System/Light/Dark
mode row, the four rounding steps, and a 10–24 px font-size slider. Every
change applies the fade and persists the look. The picker reads the theme on
every render, so the fade repaints it.

Third-party palette credit lives in `THIRD_PARTY_NOTICES.md`.

### Verification

- `cargo fmt`, `cargo check --workspace`, `cargo clippy --workspace
  --all-targets` and `cargo test --workspace` pass.
- Tests cover bundled-file parsing and validation, override round-tripping,
  unknown-key tolerance, invalid hex rejection, muted-text contrast for every
  flavour, palette polarity, mixed-theme interpolation and look persistence.
- The GUI launches with Gruvbox by default and renders the Appearance card.

## Phase 4 — component restyle

Every component and view container now reads colours, radii, spacing and type
sizes from `cx.theme()`; no `ColorScheme` or `rgb`/`hsla` literal remains
outside `colorscheme.rs` and the theme palettes.

- Buttons use the `control`/`control_small` heights, the Subtle control radius
  and the shared `secondary_hover`/`secondary_active` fills. Secondary buttons
  keep a hairline border; disabled buttons use `muted`/`muted_foreground`.
- Inputs and dropdown triggers use the `field` height and control radius, with
  the brand colour for the focused border. The dropdown menu sits on `popover`
  with the container radius, uses `selection` for the current option, and dims
  the window behind it with the `overlay` scrim. Menu height and offset are
  derived from the `field` metric.
- Sliders, switches and icon buttons use theme fills; their remaining fixed
  geometries (track thickness, thumb size, switch track) are module-level
  constants with doc comments.
- Form labels use the `Label` type step, captions use `Small`, the settings
  column title uses `Title` at bold, and the Appearance card title uses
  `Large` at semibold.
- Cards, the settings column and both preview panels use `secondary` with the
  container `radius`; padding comes from `p_2()`/`p_4()` equivalents
  (`metrics.pad` multiples). Preview scrollbars use `muted` for the track and
  `muted_foreground` for the thumb.
- `Theme::control_radius()` is 60% of the container radius, which equals
  `Rounding::Subtle` at the default `Rounded` setting. A unit test pins that
  relationship.
- Tables are not part of the app, so their tokens remain unused. Window
  transparency stays out of this phase; it is an optional later addition.

### Verification

- `cargo fmt`, `cargo check --workspace`, `cargo clippy --workspace
  --all-targets` and `cargo test --workspace` pass.
- The GUI was captured for all five flavours at all four rounding steps (20
  screenshots) with colours matching the active theme tokens, including the
  light Latte palette.
