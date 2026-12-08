# Migration guide

Softfern Core follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
This guide records API changes that require action when upgrading. Patch
releases do not remove or rename public API; breaking changes before 1.0 are
released in minor versions and documented here.

## 0.1.1

No changes are required. Version 0.1.1 is additive and keeps every 0.1.0 API.

- Optional: replace direct `ConfigManager::save` calls made on every settings
  change with `DebouncedSaver`, which coalesces rapid changes.
- Optional: enable `softfern-config`'s `async` feature to use `load_async` and
  `save_async`.

## 0.1.0

This is the first public release of `softfern-core`, `softfern-ui`,
`softfern-icons`, and `softfern-config`. No migration is required.

The 0.1 series establishes the documented API baseline. Applications should pin
a minor version, such as `0.1`, and review the changelog before moving to a new
minor version.

## Switching from Git to crates.io

If an application used the repository directly, replace the Git dependency with
the published version:

```diff
-softfern-core = { git = "https://github.com/Softfern/Softfern-Core", features = ["ui"] }
+softfern-core = { version = "0.1", features = ["ui"] }
```

Then refresh the lock file:

```text
cargo update -p softfern-core
```

The same pattern applies to `softfern-ui`, `softfern-icons`, and
`softfern-config` when they are used directly.

## Configuration schema migrations

Configuration migrations belong to the application, not to the library. When an
application changes its own settings shape, keep loading old files by
implementing `ConfigSchema::CURRENT_VERSION` and returning ordered
`ConfigMigration` entries:

```rust
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use softfern_config::{ConfigMigration, ConfigSchema, ConfigValidationError};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Settings {
    theme: String,
    font_size: u16,
}

fn add_theme(value: &mut Value) -> Result<(), String> {
    let object = value
        .as_object_mut()
        .ok_or_else(|| "configuration must be an object".to_owned())?;
    object.entry("theme").or_insert_with(|| json!("system"));
    Ok(())
}

fn add_font_size(value: &mut Value) -> Result<(), String> {
    let object = value
        .as_object_mut()
        .ok_or_else(|| "configuration must be an object".to_owned())?;
    object.entry("font_size").or_insert_with(|| json!(14));
    Ok(())
}

impl ConfigSchema for Settings {
    const CURRENT_VERSION: u64 = 2;

    fn migrations() -> &'static [ConfigMigration] {
        const MIGRATIONS: &[ConfigMigration] = &[
            ConfigMigration::new(0, "add the theme setting", add_theme),
            ConfigMigration::new(1, "add the font size setting", add_font_size),
        ];
        MIGRATIONS
    }

    fn validate(&self) -> Result<(), ConfigValidationError> {
        if !(8..=72).contains(&self.font_size) {
            return Err(ConfigValidationError::new("font_size must be between 8 and 72"));
        }
        Ok(())
    }
}
```

Migrations run in ascending order until the file reaches
`CURRENT_VERSION`. Preserve unknown fields when possible, and never change the
top-level version field name without an explicit migration. Corrupted or
unreadable files are preserved as timestamped backups by `ConfigManager`.

## Minimum supported Rust version

The minimum supported Rust version is **1.88** for the 0.1 series. A future
release that raises the MSRV will announce it in the changelog.
