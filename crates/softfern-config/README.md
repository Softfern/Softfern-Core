# softfern-config

Typed, recoverable configuration management for desktop applications. Part of
[Softfern Core](https://github.com/Softfern/Softfern-Core).

```toml
[dependencies]
softfern-config = "0.1"
serde = { version = "1", features = ["derive"] }
```

`softfern-config` loads and saves application-defined settings in JSON or TOML,
validates values, migrates older schemas, writes atomically, and preserves
corrupted files rather than silently discarding user data.

## Quick start

```rust
use serde::{Deserialize, Serialize};
use softfern_config::{
    ConfigFormat, ConfigManager, ConfigSchema, ConfigValidationError, ProjectPaths,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Settings {
    theme: String,
    font_size: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".to_owned(),
            font_size: 14,
        }
    }
}

impl ConfigSchema for Settings {
    const CURRENT_VERSION: u64 = 1;

    fn validate(&self) -> Result<(), ConfigValidationError> {
        if !(8..=72).contains(&self.font_size) {
            return Err(ConfigValidationError::new("font_size must be between 8 and 72"));
        }
        Ok(())
    }
}

let paths = ProjectPaths::new("dev.example", "Example Works", "Example Notes")
    .expect("the operating system should expose platform directories");

let manager = ConfigManager::for_project(
    &paths,
    "settings.toml",
    ConfigFormat::Toml,
    Settings::default(),
);

let loaded = manager.load()?;
println!("loaded from {:?}: {:?}", loaded.source, loaded.config);

let updated = Settings {
    theme: "dark".to_owned(),
    ..loaded.config
};
manager.save(&updated)?;
```

`ConfigManager::new` accepts an explicit path when an application manages its
own storage location. `ConfigManager::for_project` places the file in the
platform-specific configuration directory from `ProjectPaths`.

## Behavior

- Missing files are created from the supplied defaults.
- Every load validates the deserialized settings.
- Older schema versions are migrated through ordered
  `ConfigMigration` functions before the final typed deserialization.
- Parse, decode, validation, and migration failures rename the bad file to a
  timestamped `.corrupt-*` backup, then write defaults.
- Files written by a newer application version are never overwritten.
- Writes go to a temporary file in the destination directory and are moved into
  place atomically. Parent directories are created on demand.
- The manager writes only the selected configuration file, its temporary
  sibling, and timestamped backups in the same directory.

## Formats and features

| Feature | Default | Description |
| --- | --- | --- |
| `json` | Yes | JSON configuration support. |
| `toml` | Yes | TOML configuration support. |

At least one format feature must be enabled. `ConfigFormat::from_path` can infer
the format from a file extension.

## Migrations

Implement `ConfigSchema` on the application settings type. Set
`CURRENT_VERSION`, return migrations from `migrations`, and validate the final
values. Migrations operate on `serde_json::Value`, so the same migration works
for both JSON and TOML files. Preserve unknown fields whenever possible.

No network requests are made by this crate. It reads only the configuration path
provided by the application and the operating system directories used by
`ProjectPaths`.

Recovery and migration events are emitted through the `tracing` facade. The
application chooses whether to install a local subscriber; the library never
installs one or sends diagnostics off-device.

## Links

- [API documentation](https://docs.rs/softfern-config)
- [Workspace README](https://github.com/Softfern/Softfern-Core#readme)
- [Changelog](https://github.com/Softfern/Softfern-Core/blob/main/CHANGELOG.md)
- [Migration guide](https://github.com/Softfern/Softfern-Core/blob/main/MIGRATION.md)

## License

MIT. See [LICENSE](https://github.com/Softfern/Softfern-Core/blob/main/LICENSE).
