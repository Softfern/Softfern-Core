# softfern-ui

A calm, accessible design system for desktop applications built with
[Iced](https://iced.rs). Part of
[Softfern Core](https://github.com/Softfern/Softfern-Core).

```toml
[dependencies]
softfern-ui = "0.1"
iced = "0.14"
```

## What is included

- Light, dark, and system-following themes with a fern-green default accent.
- Design tokens for semantic color, typography, spacing, radii, motion, and
  interface scaling.
- Accessibility options for reduced motion, larger text, high contrast, and
  visible focus.
- Reusable components that accept a `&Theme` and return ordinary Iced widgets.
- A curated, locally bundled Hugeicons set through `softfern-icons`.

Components include buttons, icon buttons, text inputs, search bars, checkboxes,
switches, dropdowns, context menus, sidebars, toolbars, dialogs, tooltips,
notifications, loading indicators, settings pages, about pages, empty states,
and error messages. The full list is available in the
[API documentation](https://docs.rs/softfern-ui).

## Quick start

```rust
use softfern_ui::theme::{Theme, ThemeMode};
use softfern_ui::{button, ButtonVariant};

#[derive(Debug, Clone)]
enum Message {
    Save,
}

fn view(theme: &Theme) -> softfern_ui::Element<'_, Message> {
    button(theme, "Save")
        .variant(ButtonVariant::Primary)
        .on_press(Message::Save)
        .into()
}

let theme = Theme::for_mode(ThemeMode::Dark);
```

There is no global theme singleton. Applications own their `Theme` value and
pass it to the components they use.

## Theming

```rust
use softfern_ui::theme::{Theme, ThemePreference, ThemeMode};

let theme = Theme::resolve(ThemePreference::System, ThemeMode::Dark)
    .with_accent(iced::Color::from_rgb(0.14, 0.42, 0.63))
    .with_interface_scale(1.15);

assert_eq!(theme.mode, ThemeMode::Dark);
```

The theme is plain data. It can be cloned, stored in application state, and
adjusted with `with_accent`, `with_palette`, `with_typography`, `with_spacing`,
`with_radii`, `with_motion`, `with_accessibility`, and `with_interface_scale`.
`Theme::iced_theme` returns an Iced theme for standard widgets that do not use
the Softfern helpers.

Use `softfern_ui::theme::system_theme()` to read the current operating system
theme and `system_theme_changes()` to subscribe to changes. Combine them with
`ThemePreference::resolve` so users can choose light, dark, or system-following
behavior.

## Icons

The UI crate re-exports `softfern_icons::Icon`:

```rust
use softfern_ui::theme::Theme;
use softfern_ui::Icon;

fn icon(theme: &Theme) -> iced::Element<'static, ()> {
    Icon::Leaf.view(
        softfern_ui::icons::size::MD,
        theme.ui_palette().accent,
    )
}
```

The same cached SVG source is reused for every theme and color.

## Compatibility

- Iced 0.14
- Rust 1.88 minimum
- Edition 2021
- MIT license

No network requests, telemetry, analytics, or background services are included.
