use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "async")]
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::{ConfigError, ConfigSchema, ProjectPaths};

/// The on-disk configuration format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConfigFormat {
    /// Human-readable JavaScript Object Notation.
    Json,
    /// Human-readable Tom's Obvious Minimal Language.
    Toml,
}

impl ConfigFormat {
    /// Infers a format from a file extension.
    ///
    /// Returns `None` for unknown extensions.
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "json" => Some(Self::Json),
            "toml" => Some(Self::Toml),
            _ => None,
        }
    }

    /// Infers a format from a path extension.
    #[must_use]
    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        path.as_ref()
            .extension()
            .and_then(|extension| extension.to_str())
            .and_then(Self::from_extension)
    }

    /// Returns the canonical file extension, without a leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Toml => "toml",
        }
    }
}

impl std::fmt::Display for ConfigFormat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Json => "JSON",
            Self::Toml => "TOML",
        })
    }
}

/// Describes where a configuration value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigSource {
    /// The existing file was read successfully.
    Loaded,
    /// The file did not exist, so defaults were written.
    Created,
    /// The old file was preserved as a backup and defaults were restored.
    Recovered,
    /// An older file was migrated to the current schema version.
    Migrated,
}

/// A configuration value plus details about how it was loaded.
#[derive(Debug, Clone)]
pub struct LoadedConfig<T> {
    /// The validated configuration.
    pub config: T,
    /// How the value was obtained.
    pub source: ConfigSource,
    /// The preserved copy of a corrupted file, when [`ConfigSource::Recovered`]
    /// is used.
    pub backup: Option<PathBuf>,
    /// A user-presentable explanation of a recovery, when applicable.
    pub recovered_error: Option<String>,
}

/// Loads and saves one application-defined configuration type.
///
/// A manager is cheap to construct and keeps no locks or background tasks.
/// Multiple managers may point at the same file, but callers are responsible
/// for coordinating writes between them.
///
/// # Example
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use softfern_config::{ConfigFormat, ConfigManager, ConfigSchema};
///
/// #[derive(Clone, Default, Serialize, Deserialize)]
/// struct Settings {
///     #[serde(default)]
///     zoom: f32,
/// }
///
/// impl ConfigSchema for Settings {}
///
/// # let directory = std::env::temp_dir().join("softfern-config-manager-example");
/// # std::fs::create_dir_all(&directory).unwrap();
/// # let config_format = if cfg!(feature = "toml") {
/// #     ConfigFormat::Toml
/// # } else {
/// #     ConfigFormat::Json
/// # };
/// # let path = directory.join(format!("settings.{}", config_format.extension()));
/// # let _ = std::fs::remove_file(&path);
/// let manager = ConfigManager::new(
///     path,
///     config_format,
///     Settings { zoom: 1.0 },
/// );
///
/// let loaded = manager.load().unwrap();
/// assert_eq!(loaded.source, softfern_config::ConfigSource::Created);
/// assert_eq!(loaded.config.zoom, 1.0);
/// ```
#[derive(Clone)]
pub struct ConfigManager<T> {
    path: PathBuf,
    format: ConfigFormat,
    defaults: T,
}

impl<T> ConfigManager<T>
where
    T: Serialize + DeserializeOwned + Clone + ConfigSchema,
{
    /// Creates a manager for a file path, format, and default value.
    ///
    /// The parent directory is created on the first save.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>, format: ConfigFormat, defaults: T) -> Self {
        Self {
            path: path.into(),
            format,
            defaults,
        }
    }

    /// Creates a manager inside a platform-specific project directory.
    #[must_use]
    pub fn for_project(
        paths: &ProjectPaths,
        file_name: impl AsRef<Path>,
        format: ConfigFormat,
        defaults: T,
    ) -> Self {
        Self::new(paths.config_file(file_name), format, defaults)
    }

    /// Returns the configuration file path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the selected format.
    #[must_use]
    pub const fn format(&self) -> ConfigFormat {
        self.format
    }

    /// Returns the default configuration.
    #[must_use]
    pub const fn defaults(&self) -> &T {
        &self.defaults
    }

    /// Replaces the defaults used for new or recovered files.
    pub fn set_defaults(&mut self, defaults: T) {
        self.defaults = defaults;
    }

    /// Returns whether the configuration file currently exists.
    #[must_use]
    pub fn exists(&self) -> bool {
        self.path.is_file()
    }

    /// Loads and validates the configuration.
    ///
    /// - If the file does not exist, defaults are written and returned.
    /// - Older schemas are migrated when migrations are supplied.
    /// - Parse, decode, migration, and validation failures are recovered by
    ///   renaming the bad file to a timestamped `.corrupt-*` backup and writing
    ///   defaults.
    /// - Files written by a newer application version are never overwritten.
    pub fn load(&self) -> Result<LoadedConfig<T>, ConfigError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.save(&self.defaults)?;
                return Ok(LoadedConfig {
                    config: self.defaults.clone(),
                    source: ConfigSource::Created,
                    backup: None,
                    recovered_error: None,
                });
            }
            Err(source) => {
                return Err(ConfigError::Read {
                    path: self.path.clone(),
                    source,
                });
            }
        };

        let contents = match String::from_utf8(bytes) {
            Ok(contents) => contents,
            Err(error) => {
                let parse_error = ConfigError::Parse {
                    format: self.format,
                    message: format!("file is not valid UTF-8: {error}"),
                };
                return self.recover(&parse_error);
            }
        };

        match self.load_contents(&contents) {
            Ok(loaded) => Ok(loaded),
            Err(error) if error.is_recoverable() => self.recover(&error),
            Err(error) => Err(error),
        }
    }

    /// Validates and atomically saves a configuration.
    ///
    /// The value is validated first, serialized to a temporary file in the
    /// destination directory, flushed to disk, and then renamed into place.
    pub fn save(&self, config: &T) -> Result<(), ConfigError> {
        config.validate()?;
        let contents = self.serialize(config)?;
        atomic_write(&self.path, contents.as_bytes()).map_err(|source| ConfigError::Write {
            path: self.path.clone(),
            source,
        })?;
        tracing::debug!(
            path = %self.path.display(),
            "saved configuration"
        );
        Ok(())
    }

    /// Writes the current defaults, replacing any existing file.
    pub fn reset(&self) -> Result<(), ConfigError> {
        self.save(&self.defaults)
    }

    fn load_contents(&self, contents: &str) -> Result<LoadedConfig<T>, ConfigError> {
        let mut value = self.parse(contents)?;
        let mut migrated_from = None;

        if T::CURRENT_VERSION > 0 {
            let found = read_version::<T>(&value)?;

            if found > T::CURRENT_VERSION {
                tracing::warn!(
                    path = %self.path.display(),
                    found,
                    current = T::CURRENT_VERSION,
                    "refusing configuration written by a newer version"
                );
                return Err(ConfigError::FutureVersion {
                    found,
                    current: T::CURRENT_VERSION,
                });
            }

            if found < T::CURRENT_VERSION {
                migrated_from = Some(found);
                let mut version = found;

                while version < T::CURRENT_VERSION {
                    let migration = T::migrations()
                        .iter()
                        .find(|migration| migration.from_version == version)
                        .ok_or(ConfigError::MissingMigration {
                            from: version,
                            to: version + 1,
                        })?;

                    (migration.apply)(&mut value).map_err(ConfigError::Migration)?;
                    version += 1;
                    set_version::<T>(&mut value, version)?;
                }
            }
        }

        let config: T = serde_json::from_value(value)
            .map_err(|error| ConfigError::Decode(error.to_string()))?;
        config.validate()?;

        if let Some(from) = migrated_from {
            tracing::info!(
                path = %self.path.display(),
                from,
                to = T::CURRENT_VERSION,
                "migrated configuration"
            );
            self.save(&config)?;
        }

        Ok(LoadedConfig {
            config,
            source: if migrated_from.is_some() {
                ConfigSource::Migrated
            } else {
                ConfigSource::Loaded
            },
            backup: None,
            recovered_error: None,
        })
    }

    fn recover(&self, reason: &ConfigError) -> Result<LoadedConfig<T>, ConfigError> {
        let backup = backup_path(&self.path);
        fs::create_dir_all(parent_directory(&self.path)?).map_err(|source| ConfigError::Write {
            path: self.path.clone(),
            source,
        })?;
        fs::rename(&self.path, &backup).map_err(|source| ConfigError::Backup {
            path: self.path.clone(),
            source,
        })?;
        self.save(&self.defaults)?;

        tracing::warn!(
            path = %self.path.display(),
            backup = %backup.display(),
            error = %reason,
            "recovered corrupt configuration"
        );

        Ok(LoadedConfig {
            config: self.defaults.clone(),
            source: ConfigSource::Recovered,
            backup: Some(backup),
            recovered_error: Some(reason.to_string()),
        })
    }

    fn parse(&self, contents: &str) -> Result<Value, ConfigError> {
        match self.format {
            ConfigFormat::Json => {
                #[cfg(feature = "json")]
                {
                    serde_json::from_str(contents).map_err(|error| ConfigError::Parse {
                        format: self.format,
                        message: error.to_string(),
                    })
                }
                #[cfg(not(feature = "json"))]
                {
                    Err(ConfigError::FormatDisabled(self.format))
                }
            }
            ConfigFormat::Toml => {
                #[cfg(feature = "toml")]
                {
                    let value: toml::Value =
                        toml::from_str(contents).map_err(|error| ConfigError::Parse {
                            format: self.format,
                            message: error.to_string(),
                        })?;
                    serde_json::to_value(value).map_err(|error| ConfigError::Parse {
                        format: self.format,
                        message: error.to_string(),
                    })
                }
                #[cfg(not(feature = "toml"))]
                {
                    Err(ConfigError::FormatDisabled(self.format))
                }
            }
        }
    }

    fn serialize(&self, config: &T) -> Result<String, ConfigError> {
        let mut value = serde_json::to_value(config)
            .map_err(|error| ConfigError::Serialize(error.to_string()))?;

        if T::CURRENT_VERSION > 0 {
            set_version::<T>(&mut value, T::CURRENT_VERSION)?;
        }

        let mut contents = match self.format {
            ConfigFormat::Json => {
                #[cfg(feature = "json")]
                {
                    serde_json::to_string_pretty(&value)
                        .map_err(|error| ConfigError::Serialize(error.to_string()))?
                }
                #[cfg(not(feature = "json"))]
                {
                    return Err(ConfigError::FormatDisabled(self.format));
                }
            }
            ConfigFormat::Toml => {
                #[cfg(feature = "toml")]
                {
                    toml::to_string_pretty(&value)
                        .map_err(|error| ConfigError::Serialize(error.to_string()))?
                }
                #[cfg(not(feature = "toml"))]
                {
                    return Err(ConfigError::FormatDisabled(self.format));
                }
            }
        };

        if !contents.ends_with('\n') {
            contents.push('\n');
        }

        Ok(contents)
    }
}

#[cfg(feature = "async")]
impl<T> ConfigManager<T>
where
    T: Serialize + DeserializeOwned + Clone + ConfigSchema + Send + 'static,
{
    /// Loads the configuration without blocking the calling task.
    ///
    /// The file is read and parsed on a short-lived worker thread, so the
    /// future can be awaited from any executor, including the Iced runtime,
    /// without stalling it. Behaviour is identical to [`ConfigManager::load`].
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`ConfigManager::load`], or an I/O error if
    /// the worker thread cannot be started.
    pub async fn load_async(&self) -> Result<LoadedConfig<T>, ConfigError> {
        let manager = self.clone();
        run_on_worker(self.path.clone(), "softfern-config-load", move || {
            manager.load()
        })
        .await
    }

    /// Validates and saves the configuration without blocking the calling task.
    ///
    /// Behaviour is identical to [`ConfigManager::save`]; only the file I/O
    /// runs on a worker thread.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`ConfigManager::save`], or an I/O error if
    /// the worker thread cannot be started.
    pub async fn save_async(&self, config: T) -> Result<(), ConfigError> {
        let manager = self.clone();
        run_on_worker(self.path.clone(), "softfern-config-save", move || {
            manager.save(&config)
        })
        .await
    }
}

#[cfg(feature = "async")]
async fn run_on_worker<R, F>(path: PathBuf, name: &str, work: F) -> Result<R, ConfigError>
where
    R: Send + 'static,
    F: FnOnce() -> Result<R, ConfigError> + Send + 'static,
{
    let (sender, receiver) = futures_channel::oneshot::channel();
    thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            // The receiver is gone only if the awaiting future was dropped,
            // in which case the result is no longer wanted.
            let _ = sender.send(work());
        })
        .map_err(|source| ConfigError::Write {
            path: path.clone(),
            source,
        })?;

    receiver.await.unwrap_or_else(|_| {
        Err(ConfigError::Write {
            path,
            source: io::Error::other("the configuration worker stopped before completing"),
        })
    })
}

fn read_version<T: ConfigSchema>(value: &Value) -> Result<u64, ConfigError> {
    match value.get(T::VERSION_FIELD) {
        None => Ok(0),
        Some(version) => version.as_u64().ok_or_else(|| {
            ConfigError::Decode(format!(
                "schema field `{}` must be a non-negative integer",
                T::VERSION_FIELD
            ))
        }),
    }
}

fn set_version<T: ConfigSchema>(value: &mut Value, version: u64) -> Result<(), ConfigError> {
    let object = value.as_object_mut().ok_or_else(|| {
        ConfigError::Decode("the configuration root must be an object or table".to_owned())
    })?;
    object.insert(T::VERSION_FIELD.to_owned(), Value::from(version));
    Ok(())
}

fn parent_directory(path: &Path) -> Result<&Path, ConfigError> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| ConfigError::MissingParent(path.to_path_buf()))
}

fn backup_path(path: &Path) -> PathBuf {
    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let file_name = path
        .file_name()
        .map_or_else(|| "configuration".into(), |name| name.to_string_lossy());
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());

    let mut candidate = parent.join(format!("{file_name}.corrupt-{timestamp}"));
    let mut suffix = 1_u32;
    while candidate.exists() {
        candidate = parent.join(format!("{file_name}.corrupt-{timestamp}-{suffix}"));
        suffix += 1;
    }
    candidate
}

fn atomic_write(path: &Path, contents: &[u8]) -> io::Result<()> {
    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    fs::create_dir_all(parent)?;

    let file_name = path
        .file_name()
        .map_or_else(|| "configuration".into(), |name| name.to_string_lossy());

    let mut temporary_path = None;
    for _ in 0..100 {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{file_name}.tmp-{}-{counter}", std::process::id()));

        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let result = (|| {
                    file.write_all(contents)?;
                    file.flush()?;
                    file.sync_all()
                })();

                if let Err(error) = result {
                    drop(file);
                    let _ = fs::remove_file(&candidate);
                    return Err(error);
                }

                temporary_path = Some(candidate);
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }

    let temporary_path = temporary_path.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not allocate a temporary configuration file",
        )
    })?;

    if let Err(error) = fs::rename(&temporary_path, path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(error);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ConfigFormat, ConfigManager, ConfigSource};
    use crate::{ConfigSchema, ConfigValidationError};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Settings {
        name: String,
        count: u32,
    }

    impl Default for Settings {
        fn default() -> Self {
            Self {
                name: "Example".into(),
                count: 3,
            }
        }
    }

    impl ConfigSchema for Settings {
        fn validate(&self) -> Result<(), ConfigValidationError> {
            if self.name.trim().is_empty() {
                return Err(ConfigValidationError::new("name cannot be empty"));
            }
            Ok(())
        }
    }

    fn manager(directory: &std::path::Path, format: ConfigFormat) -> ConfigManager<Settings> {
        ConfigManager::new(
            directory.join(format!("settings.{}", format.extension())),
            format,
            Settings::default(),
        )
    }

    fn available_format() -> ConfigFormat {
        #[cfg(feature = "json")]
        {
            ConfigFormat::Json
        }
        #[cfg(all(not(feature = "json"), feature = "toml"))]
        {
            ConfigFormat::Toml
        }
    }

    fn invalid_contents(format: ConfigFormat) -> &'static str {
        match format {
            ConfigFormat::Json => r#"{"name":"","count":1}"#,
            ConfigFormat::Toml => "name = \"\"\ncount = 1\n",
        }
    }

    fn malformed_contents(format: ConfigFormat) -> &'static str {
        match format {
            ConfigFormat::Json => r#"{"name":"broken""#,
            ConfigFormat::Toml => "this is not toml [",
        }
    }

    #[test]
    fn creates_defaults_when_missing() {
        let directory = tempfile::tempdir().unwrap();
        let manager = manager(directory.path(), available_format());

        let loaded = manager.load().unwrap();

        assert_eq!(loaded.source, ConfigSource::Created);
        assert_eq!(loaded.config, Settings::default());
        assert!(manager.exists());
    }

    #[test]
    fn round_trips_supported_formats() {
        let mut formats = Vec::new();
        #[cfg(feature = "json")]
        formats.push(ConfigFormat::Json);
        #[cfg(feature = "toml")]
        formats.push(ConfigFormat::Toml);

        for format in formats {
            let directory = tempfile::tempdir().unwrap();
            let manager = manager(directory.path(), format);
            let expected = Settings {
                name: "Saved".into(),
                count: 42,
            };

            manager.save(&expected).unwrap();
            let loaded = manager.load().unwrap();

            assert_eq!(loaded.source, ConfigSource::Loaded);
            assert_eq!(loaded.config, expected);
        }
    }

    #[test]
    fn saves_repeatedly_with_atomic_writes() {
        let directory = tempfile::tempdir().unwrap();
        let manager = manager(directory.path(), available_format());

        for count in 0..5 {
            manager
                .save(&Settings {
                    name: format!("save-{count}"),
                    count,
                })
                .unwrap();
        }

        assert_eq!(manager.load().unwrap().config.count, 4);
        let leftovers = std::fs::read_dir(directory.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp-"))
            .count();
        assert_eq!(leftovers, 0);
    }

    #[test]
    fn recovery_preserves_corrupt_file() {
        let directory = tempfile::tempdir().unwrap();
        let format = available_format();
        let manager = manager(directory.path(), format);
        let malformed = malformed_contents(format);
        std::fs::write(manager.path(), malformed).unwrap();

        let loaded = manager.load().unwrap();

        assert_eq!(loaded.source, ConfigSource::Recovered);
        assert_eq!(loaded.config, Settings::default());
        let backup = loaded.backup.expect("backup path");
        assert!(backup.exists());
        assert_eq!(std::fs::read_to_string(backup).unwrap(), malformed);
        assert_eq!(manager.load().unwrap().source, ConfigSource::Loaded);
    }

    #[test]
    fn validation_failure_recovers_with_backup() {
        let directory = tempfile::tempdir().unwrap();
        let format = available_format();
        let manager = manager(directory.path(), format);
        manager
            .save(&Settings {
                name: String::new(),
                count: 1,
            })
            .unwrap_err();

        std::fs::write(manager.path(), invalid_contents(format)).unwrap();

        let loaded = manager.load().unwrap();
        assert_eq!(loaded.source, ConfigSource::Recovered);
        assert!(loaded.recovered_error.unwrap().contains("validation"));
    }

    #[cfg(feature = "json")]
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct MigratingSettings {
        name: String,
        #[serde(default)]
        theme: Option<String>,
    }

    #[cfg(feature = "json")]
    fn add_theme(value: &mut serde_json::Value) -> Result<(), String> {
        let object = value
            .as_object_mut()
            .ok_or_else(|| "expected object".to_owned())?;
        object.insert("theme".into(), serde_json::json!("system"));
        Ok(())
    }

    #[cfg(feature = "json")]
    static MIGRATIONS: &[crate::ConfigMigration] =
        &[crate::ConfigMigration::new(0, "add theme", add_theme)];

    #[cfg(feature = "json")]
    impl ConfigSchema for MigratingSettings {
        const CURRENT_VERSION: u64 = 1;

        fn migrations() -> &'static [crate::ConfigMigration] {
            MIGRATIONS
        }
    }

    #[cfg(feature = "json")]
    #[test]
    fn migrates_old_schema_and_persists_version() {
        let directory = tempfile::tempdir().unwrap();
        let manager = ConfigManager::new(
            directory.path().join("settings.json"),
            ConfigFormat::Json,
            MigratingSettings {
                name: "Default".into(),
                theme: None,
            },
        );
        std::fs::write(manager.path(), r#"{"name":"Old configuration"}"#).unwrap();

        let loaded = manager.load().unwrap();

        assert_eq!(loaded.source, ConfigSource::Migrated);
        assert_eq!(loaded.config.name, "Old configuration");
        assert_eq!(loaded.config.theme.as_deref(), Some("system"));

        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(manager.path()).unwrap()).unwrap();
        assert_eq!(saved["version"], 1);
    }

    #[cfg(feature = "json")]
    #[test]
    fn refuses_to_overwrite_future_versions() {
        let directory = tempfile::tempdir().unwrap();
        let manager = ConfigManager::new(
            directory.path().join("settings.json"),
            ConfigFormat::Json,
            MigratingSettings {
                name: "Default".into(),
                theme: None,
            },
        );
        let future = r#"{"version":99,"name":"Future","theme":"dark"}"#;
        std::fs::write(manager.path(), future).unwrap();

        let error = manager.load().unwrap_err();

        assert!(matches!(
            error,
            crate::ConfigError::FutureVersion { found: 99, .. }
        ));
        assert_eq!(std::fs::read_to_string(manager.path()).unwrap(), future);
    }

    #[cfg(feature = "async")]
    #[test]
    fn async_load_and_save_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let manager = manager(directory.path(), available_format());
        let expected = Settings {
            name: "Async".into(),
            count: 7,
        };

        futures_lite::future::block_on(async {
            manager.save_async(expected.clone()).await.unwrap();
            let loaded = manager.load_async().await.unwrap();
            assert_eq!(loaded.source, ConfigSource::Loaded);
            assert_eq!(loaded.config, expected);
        });
    }

    #[test]
    fn infers_formats() {
        assert_eq!(
            ConfigFormat::from_extension("json"),
            Some(ConfigFormat::Json)
        );
        assert_eq!(
            ConfigFormat::from_extension(".TOML"),
            Some(ConfigFormat::Toml)
        );
        assert_eq!(ConfigFormat::from_extension("yaml"), None);
        assert_eq!(
            ConfigFormat::from_path("/tmp/settings.toml"),
            Some(ConfigFormat::Toml)
        );
    }
}
