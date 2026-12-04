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
