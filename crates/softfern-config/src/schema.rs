use serde_json::Value;

use crate::ConfigValidationError;

/// A migration from one integer schema version to the next.
///
/// Migrations operate on a generic JSON value so the same migration works for
/// both JSON and TOML files. Functions should preserve unknown fields whenever
/// possible.
///
/// ```
/// use softfern_config::ConfigMigration;
///
/// fn add_zoom(value: &mut serde_json::Value) -> Result<(), String> {
///     let object = value
///         .as_object_mut()
///         .ok_or_else(|| "configuration must be an object".to_owned())?;
///     object
///         .entry("zoom")
///         .or_insert_with(|| serde_json::json!(1.0));
///     Ok(())
/// }
///
/// const MIGRATIONS: &[ConfigMigration] = &[ConfigMigration::new(
///     0,
///     "add the zoom setting",
///     add_zoom,
/// )];
/// ```
#[derive(Clone, Copy)]
pub struct ConfigMigration {
    /// The schema version this migration upgrades from.
    pub from_version: u64,
    /// A short description useful in diagnostics.
    pub description: &'static str,
    /// The migration function. It receives the entire configuration document.
    pub apply: fn(&mut Value) -> Result<(), String>,
}

impl ConfigMigration {
    /// Creates a migration.
    #[must_use]
    pub const fn new(
        from_version: u64,
        description: &'static str,
        apply: fn(&mut Value) -> Result<(), String>,
    ) -> Self {
        Self {
            from_version,
            description,
            apply,
        }
    }
}

impl std::fmt::Debug for ConfigMigration {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfigMigration")
            .field("from_version", &self.from_version)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

/// Describes how an application configuration is validated and migrated.
///
/// Implement this trait on the application's own settings type. All methods
/// have defaults, so an initial schema only needs an empty implementation.
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use softfern_config::{ConfigSchema, ConfigValidationError};
///
/// #[derive(Clone, Serialize, Deserialize)]
/// struct Settings {
///     font_size: u16,
/// }
///
/// impl ConfigSchema for Settings {
///     const CURRENT_VERSION: u64 = 1;
///
///     fn validate(&self) -> Result<(), ConfigValidationError> {
///         if !(8..=72).contains(&self.font_size) {
///             return Err(ConfigValidationError::new("font size must be 8-72"));
///         }
///         Ok(())
///     }
/// }
/// ```
pub trait ConfigSchema {
    /// The newest schema version understood by this build.
    ///
    /// Version `0` denotes an unversioned schema. When this is `0`, migration
    /// support and version fields are skipped.
    const CURRENT_VERSION: u64 = 0;

    /// The top-level field used to store the schema version.
    ///
    /// This can be changed if an application already uses `version` for an
    /// unrelated value.
    const VERSION_FIELD: &'static str = "version";

    /// Returns migrations in any order. Each `from_version` must be unique.
    fn migrations() -> &'static [ConfigMigration] {
        &[]
    }

    /// Validates application-specific invariants after deserialization.
    fn validate(&self) -> Result<(), ConfigValidationError> {
        Ok(())
    }
}
