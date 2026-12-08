//! Typed, recoverable configuration management for desktop applications.
//!
//! `softfern-config` stores application-defined settings in JSON or TOML,
//! validates them, migrates older schemas, writes atomically, and preserves
//! corrupted files instead of silently discarding user data.
//!
//! ```
//! use serde::{Deserialize, Serialize};
//! use softfern_config::{ConfigFormat, ConfigManager, ConfigSchema, ConfigValidationError};
//!
//! #[derive(Debug, Clone, Default, Serialize, Deserialize)]
//! struct Settings {
//!     theme: String,
//! }
//!
//! impl ConfigSchema for Settings {
//!     fn validate(&self) -> Result<(), ConfigValidationError> {
//!         if self.theme.is_empty() {
//!             return Err(ConfigValidationError::new("theme cannot be empty"));
//!         }
//!         Ok(())
//!     }
//! }
//!
//! # let directory = std::env::temp_dir().join("softfern-config-doc-example");
//! # std::fs::create_dir_all(&directory).unwrap();
//! let config_format = if cfg!(feature = "toml") {
//!     ConfigFormat::Toml
//! } else {
//!     ConfigFormat::Json
//! };
//! let manager = ConfigManager::new(
//!     directory.join(format!("settings.{}", config_format.extension())),
//!     config_format,
//!     Settings { theme: "system".into() },
//! );
//!
//! manager.save(&Settings { theme: "dark".into() }).unwrap();
//! let loaded = manager.load().unwrap();
//! assert_eq!(loaded.config.theme, "dark");
//! ```
//!
//! The manager never writes outside the path it was given. It performs no
//! network requests and does not read environment variables other than those
//! used by the [`directories`] crate when [`ProjectPaths`] is constructed.
//!
//! Recovery and migration events are emitted through the [`tracing`] facade so
//! applications can connect them to their own local subscriber. Softfern Config
//! never installs a global subscriber and never sends diagnostics off-device.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod debounce;
mod error;
mod manager;
mod paths;
mod schema;

pub use debounce::DebouncedSaver;
pub use error::{ConfigError, ConfigValidationError};
pub use manager::{ConfigFormat, ConfigManager, ConfigSource, LoadedConfig};
pub use paths::ProjectPaths;
pub use schema::{ConfigMigration, ConfigSchema};

#[cfg(not(any(feature = "json", feature = "toml")))]
compile_error!("softfern-config requires at least one of the `json` or `toml` features");
