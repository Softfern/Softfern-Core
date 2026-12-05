# softfern-core

A small compatibility crate and the recommended entry point for
[Softfern Core](https://github.com/Softfern/Softfern-Core).

`softfern-core` provides validated application metadata and optional re-exports
of the Softfern UI, icon, and configuration crates. The default feature set is
empty, so applications only compile the foundation they use.

```toml
[dependencies]
softfern-core = { version = "0.1", features = ["ui", "config"] }
```

## Application metadata

```rust
use softfern_core::AppMetadata;

let metadata = AppMetadata::new(
    "Example Notes",
    "1.2.0",
    "dev.example.notes",
    "Example Works",
)
.with_description("A local-first note taking application.")
.with_repository("https://example.dev/notes")
.with_license("MIT")
.with_copyright("Copyright 2026 Example Works");

metadata.validate().expect("metadata should be complete");
```

With the `ui` feature, metadata can be passed to the shared About page through
`softfern_core::about_info`.

## Features

| Feature | Enables |
| --- | --- |
| `ui` | `softfern-ui` themes and components, plus `icons`. |
| `icons` | The bundled `softfern-icons` set. |
| `config` | `softfern-config` JSON and TOML management. |
| `full` | All of the above. |

No module performs network requests. Softfern Core has no telemetry, analytics,
advertising, or accounts. Applications remain free to add optional network
behavior themselves.

## Links

- [API documentation](https://docs.rs/softfern-core)
- [Workspace README](https://github.com/Softfern/Softfern-Core#readme)
- [Changelog](https://github.com/Softfern/Softfern-Core/blob/main/CHANGELOG.md)
- [Migration guide](https://github.com/Softfern/Softfern-Core/blob/main/MIGRATION.md)

## License

MIT. See [LICENSE](https://github.com/Softfern/Softfern-Core/blob/main/LICENSE).
