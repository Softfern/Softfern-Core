use std::io;
use std::path::PathBuf;

use crate::ConfigFormat;

/// A human-readable validation failure returned by [`crate::ConfigSchema`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct ConfigValidationError {
    /// A message suitable for display in application settings.
    pub message: String,
}

impl ConfigValidationError {
    /// Creates a validation error from a message.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<&str> for ConfigValidationError {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

impl From<String> for ConfigValidationError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

/// An error produced by configuration loading, saving, validation, or
/// migration.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// A configuration file could not be read.
    #[error("could not read configuration at {path}: {source}")]
    Read {
        /// The affected path.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },
    /// A configuration file could not be written.
    #[error("could not write configuration at {path}: {source}")]
    Write {
        /// The affected path.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },
    /// The file contents are not valid for the selected format.
    #[error("could not parse {format} configuration: {message}")]
    Parse {
        /// The selected configuration format.
        format: ConfigFormat,
        /// The parser error, normalized to a stable string.
        message: String,
    },
    /// Parsed configuration did not match the application's schema.
    #[error("configuration does not match the application schema: {0}")]
    Decode(String),
    /// A configuration value could not be serialized.
    #[error("could not serialize configuration: {0}")]
    Serialize(String),
    /// A corrupted configuration file could not be moved to a backup path.
    #[error("could not preserve corrupted configuration at {path}: {source}")]
    Backup {
        /// The original configuration path.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },
    /// The application's validation rules rejected the configuration.
    #[error("configuration validation failed: {0}")]
    Validation(#[from] ConfigValidationError),
    /// A migration function failed.
    #[error("configuration migration failed: {0}")]
    Migration(String),
    /// No migration exists for the next required schema version.
    #[error("no configuration migration from version {from} to version {to}")]
    MissingMigration {
        /// The version being migrated from.
        from: u64,
        /// The next version that needs a migration.
        to: u64,
    },
    /// The file was written by a newer application version.
    #[error(
        "configuration version {found} is newer than the supported version {current}; \
         refusing to overwrite it"
    )]
    FutureVersion {
        /// The version found in the file.
        found: u64,
        /// The version supported by this build.
        current: u64,
    },
    /// The selected format was disabled at compile time.
    #[error("the {0} configuration format is not enabled in this build")]
    FormatDisabled(ConfigFormat),
    /// The file path has no parent directory.
    #[error("configuration path {0} has no parent directory")]
    MissingParent(PathBuf),
}

impl ConfigError {
    pub(crate) fn is_recoverable(&self) -> bool {
        matches!(
            self,
            Self::Parse { .. }
                | Self::Decode(_)
                | Self::Validation(_)
                | Self::Migration(_)
                | Self::MissingMigration { .. }
        )
    }
}
