<p align="center">
  <img src="https://github.com/Softfern.png?size=200" width="88" height="88" alt="Softfern">
</p>

<h1 align="center">Softfern Core</h1>

<p align="center">
  A privacy-respecting foundation for modern Rust desktop applications built with Iced.
</p>

<p align="center">
  <a href="https://crates.io/crates/softfern-core"><img src="https://shieldcn.dev/crates/softfern-core.svg" alt="crates.io version"></a>
  <a href="https://crates.io/crates/softfern-core"><img src="https://shieldcn.dev/crates/d/softfern-core.svg" alt="crates.io downloads"></a>
  <a href="https://github.com/Softfern/Softfern-Core/blob/main/LICENSE"><img src="https://shieldcn.dev/crates/license/softfern-core.svg" alt="MIT license"></a>
  <a href="https://github.com/Softfern/Softfern-Core/actions/workflows/ci.yml"><img src="https://shieldcn.dev/github/ci/Softfern/Softfern-Core.svg" alt="CI status"></a>
</p>

## Overview

Softfern Core is a small, modular foundation for local-first desktop software. It
brings a consistent design system, a curated icon set, and recoverable
configuration to applications built with [Iced](https://iced.rs), without adding
telemetry, accounts, advertising, or background network activity.

The workspace is intentionally split so applications can depend on exactly the
pieces they need:

| Crate | Purpose |
| --- | --- |
| [`softfern-core`](https://crates.io/crates/softfern-core) | Facade crate with application metadata and optional re-exports. |
| [`softfern-ui`](https://crates.io/crates/softfern-ui) | Themes, design tokens, accessibility settings, and reusable components. |
| [`softfern-icons`](https://crates.io/crates/softfern-icons) | 96 curated Hugeicons Stroke Rounded icons with cached Iced rendering. |
| [`softfern-config`](https://crates.io/crates/softfern-config) | Typed JSON and TOML settings, validation, migrations, and safe recovery. |

The default `softfern-core` feature set is empty. Enable only the modules an
application uses.

## Quick start

```toml
[dependencies]
softfern-core = { version = "0.1", features = ["ui", "config"] }
iced = "0.14"

# Add the renderer and platform features your targets need. The examples in
# this repository use tiny-skia, x11, and wayland.
```

```rust
use softfern_core::ui::theme::{Theme, ThemeMode};
use softfern_core::ui::{button, ButtonVariant};

#[derive(Debug, Clone)]
enum Message {
    Save,
}

fn view(theme: &Theme) -> iced::Element<'_, Message> {
    button(theme, "Save")
        .variant(ButtonVariant::Primary)
        .on_press(Message::Save)
        .into()
}

let theme = Theme::for_mode(ThemeMode::Dark);
```

The sibling crates can also be used independently:

```toml
softfern-ui = "0.1"
softfern-icons = "0.1"
softfern-config = "0.1"
```

A Git dependency is supported as well:

```toml
softfern-core = { git = "https://github.com/Softfern/Softfern-Core", features = ["full"] }
```

Published crates and public Git dependencies require no account, API key, or authentication.

## Features

`softfern-core` exposes the workspace through opt-in features:

| Feature | Enables |
| --- | --- |
| `ui` | `softfern-ui` and its themed components. Also enables `icons`. |
| `icons` | The bundled `softfern-icons` set. |
| `config` | `softfern-config` and its JSON/TOML managers. |
| `full` | `ui`, `icons`, and `config`. |

`softfern-ui` includes light, dark, and system-following themes with a
fern-green default accent, typography and spacing tokens, interface scaling,
reduced-motion and high-contrast accessibility options, and the shared component
library. `softfern-config` supports JSON, TOML, schema validation, ordered
migrations, atomic writes, timestamped corruption backups, platform-specific
directories, and local `tracing` diagnostics. Settings can be saved off the UI
thread with `DebouncedSaver` or, behind the optional `async` feature, with
`load_async` and `save_async`.

## Examples

The workspace includes four runnable examples:

```text
cargo run -p example-basic       # Minimal application and theme toggle
cargo run -p example-components  # Component gallery
cargo run -p example-settings    # Config persistence and validation
cargo run -p example-themes      # Theme and token playground
```

The examples use Iced's software renderer so they can run without a GPU.

## Documentation

API documentation is published on docs.rs for
[`softfern-core`](https://docs.rs/softfern-core),
[`softfern-ui`](https://docs.rs/softfern-ui),
[`softfern-icons`](https://docs.rs/softfern-icons), and
[`softfern-config`](https://docs.rs/softfern-config).

Public APIs are documented and follow semantic versioning. The current minimum
supported Rust version is **1.88** (edition 2021). Changes and upgrade notes are
recorded in [CHANGELOG.md](CHANGELOG.md) and [MIGRATION.md](MIGRATION.md).

## Privacy

Softfern Core contains no telemetry, analytics, advertising, accounts, or
background network requests. Icons are bundled at compile time and are never
downloaded at runtime. Configuration is written only to the paths an application
chooses. Network access remains an application-level decision.

## Development

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --all-features --release
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
```

The icon set can be reproduced from the pinned upstream revision with
`python3 scripts/sync-icons.py`; use `--check` to verify the bundled files
without writing. On Windows, run `python scripts/sync-icons.py` instead.

Releases are published by pushing a `vX.Y.Z` tag. The publish workflow verifies
that the tag matches the workspace version, runs the test suite, and publishes
the crates in dependency order. Configure `CARGO_REGISTRY_TOKEN` as a repository
secret and use it from the protected `crates-io` environment.

## License

Softfern Core is released under the [MIT License](LICENSE).

The bundled Hugeicons free icons are also MIT licensed. See
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) and
[`crates/softfern-icons/assets/HUGEICONS-LICENSE.md`](crates/softfern-icons/assets/HUGEICONS-LICENSE.md)
for the complete notice. Hugeicons Pro assets are not included and are not
redistributed by this project.
