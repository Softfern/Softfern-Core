# softfern-icons

A curated set of 96 Hugeicons **Stroke Rounded** icons, bundled directly in the
crate for offline, theme-aware desktop applications. Part of
[Softfern Core](https://github.com/Softfern/Softfern-Core).

```toml
[dependencies]
softfern-icons = "0.1"
```

Icons are compiled into the binary. Nothing is downloaded at runtime, and each
SVG is decoded once per process through a shared handle cache.

## Usage with Iced

```rust
use softfern_icons::{size, Icon};

let color = iced::Color::from_rgb(0.18, 0.44, 0.26);
let leaf: iced::Element<'static, ()> = Icon::Leaf.view(size::MD, color);
```

`softfern_icons::view(icon, size, color)` is also available. The renderer applies
the requested color, so one cached source works for light and dark themes.

## Usage without Iced

Disable the default `iced` feature when only the SVG sources are needed:

```toml
softfern-icons = { version = "0.1", default-features = false }
```

```rust
use softfern_icons::Icon;

assert_eq!(Icon::Search.name(), "search-01");
assert!(Icon::Search.svg().starts_with("<svg"));
assert_eq!(Icon::from_name("search-01.svg"), Some(Icon::Search));

let themed = Icon::Alert.rendered_svg("#a33b32");
assert!(!themed.contains(softfern_icons::SOURCE_STROKE_COLOR));
```

`Icon::ALL` contains every bundled icon. `Icon::name` returns the stable
kebab-case name, `Icon::from_name` performs a lookup, and `Icon::svg` returns the
original source. The `handle` helpers return cached
`iced::widget::svg::Handle` values.

## Icon set and licensing

The bundled icons come from the Hugeicons free icon set, which is MIT licensed.
The upstream notice is included in
[`assets/HUGEICONS-LICENSE.md`](https://github.com/Softfern/Softfern-Core/blob/main/crates/softfern-icons/assets/HUGEICONS-LICENSE.md)
and exposed as `HUGEICONS_LICENSE`.

The assets are pinned to Hugeicons revision
`d6da3bbb86dab22c2a6659430cce2782f699a115`. Only free-tier Stroke Rounded icons
are redistributed. Hugeicons Pro assets are not included; do not add them to this
crate.

The full third-party notice is in
[THIRD_PARTY_LICENSES.md](https://github.com/Softfern/Softfern-Core/blob/main/THIRD_PARTY_LICENSES.md).

## Maintaining the set

From the repository root:

```text
python3 scripts/sync-icons.py          # update the bundled SVGs
python3 scripts/sync-icons.py --check  # verify without writing
```

The script reads the icon names from `src/lib.rs` and downloads each file from
the pinned Hugeicons revision. Review the resulting diff before committing. On Windows, use `python` in place of `python3`.

## Compatibility

- Rust 1.88 minimum
- Iced 0.14 for the optional `iced` feature (enabled by default)
- MIT license

No network requests are made by the crate itself.
