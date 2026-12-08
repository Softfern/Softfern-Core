# Changelog

All notable changes to Softfern Core are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-08

A performance release. All public APIs from 0.1.0 are unchanged; no migration
steps are required.

### Added

- `softfern-config`: `DebouncedSaver`, which coalesces rapid settings changes
  and writes the latest value on a background thread after a quiet period.
  `schedule` returns immediately, `flush` waits for the write, and dropping the
  saver writes any pending value.
- `softfern-config`: optional `async` feature with `ConfigManager::load_async`
  and `ConfigManager::save_async`. They are runtime-agnostic and perform file I/O
  off the calling task.
- `softfern-config`: `ConfigManager` now implements `Clone`.
- Internal Criterion benchmarks and allocation/startup reports in the unpublished
  `benchmarks` workspace member.

### Changed

- `softfern-icons`: the first use of an icon creates only that icon's Iced handle.
  Previously, the first use of any icon built handles for all 96 icons. The
  cold-path measurement dropped from 97 allocations (7,824 bytes) to one
  allocation (48 bytes).

### Not changed

- Theme resolution, token accessors, and component construction were already
  allocation-free or near it in measurements, so they were left unchanged.

## [0.1.0] - 2026-12-06

The first public release of Softfern Core.

### Added

- Workspace with `softfern-core`, `softfern-ui`, `softfern-icons`, and
  `softfern-config`.
- Validated application metadata and an optional About-page adapter.
- Light, dark, and system-following themes with a fern-green default accent and
  customizable branding colors.
- Semantic color palettes, typography roles, spacing and radius scales, motion
  tokens, interface scaling, reduced motion, larger text, high contrast, and
  focus visibility.
- Reusable Iced components: buttons, icon buttons, text inputs, search bars,
  checkboxes, switches, dropdowns, context menus, sidebars, toolbars, dialogs,
  tooltips, notifications, loading indicators, settings pages, about pages,
  empty states, and error messages.
- A curated set of 96 Hugeicons Stroke Rounded SVGs, bundled locally with cached
  Iced handles, theme-aware color, and upstream MIT notices.
- Typed JSON and TOML configuration with schema versions, ordered migrations,
  validation, platform-specific directories, atomic writes, timestamped
  corruption recovery, and local `tracing` diagnostics.
- Basic, component gallery, settings, and theme playground examples.
- Formatting, linting, test, release-build, documentation, and publishing
  workflows for GitHub Actions.
- Root documentation covering installation, repository and crates.io usage,
  privacy, licensing, changelog, and migration policy.
