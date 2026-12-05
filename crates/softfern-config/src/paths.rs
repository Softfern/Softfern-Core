use std::path::{Path, PathBuf};

use directories::ProjectDirs;

/// Platform-specific directories for one application.
///
/// The directories follow the conventions of the host operating system through
/// the [`directories`] crate:
///
/// - Windows: `%APPDATA%\Organization\Application`
/// - macOS: `~/Library/Application Support/qualifier.organization.application`
/// - Linux and other XDG systems: `$XDG_CONFIG_HOME/application` by default
///
/// Use a stable reverse-domain qualifier and avoid changing the organization or
/// application names after release, because doing so changes the storage
/// location.
#[derive(Debug, Clone)]
pub struct ProjectPaths {
    project: ProjectDirs,
}

impl ProjectPaths {
    /// Creates platform-specific paths for an application.
    ///
    /// Returns `None` when the operating system does not expose a home or
    /// configuration directory.
    #[must_use]
    pub fn new(qualifier: &str, organization: &str, application: &str) -> Option<Self> {
        ProjectDirs::from(qualifier, organization, application).map(|project| Self { project })
    }

    /// Returns the platform-specific configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        self.project.config_dir()
    }

    /// Returns the platform-specific data directory.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        self.project.data_dir()
    }

    /// Returns the platform-specific cache directory.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        self.project.cache_dir()
    }

    /// Builds a path inside the configuration directory.
    ///
    /// The returned path is not created until configuration is saved.
    #[must_use]
    pub fn config_file(&self, file_name: impl AsRef<Path>) -> PathBuf {
        self.config_dir().join(file_name)
    }

    /// Builds a path inside the data directory.
    #[must_use]
    pub fn data_file(&self, file_name: impl AsRef<Path>) -> PathBuf {
        self.data_dir().join(file_name)
    }

    /// Builds a path inside the cache directory.
    #[must_use]
    pub fn cache_file(&self, file_name: impl AsRef<Path>) -> PathBuf {
        self.cache_dir().join(file_name)
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectPaths;

    #[test]
    fn exposes_platform_directories() {
        let Some(paths) = ProjectPaths::new("dev.example", "Example", "Example Notes") else {
            return;
        };

        assert!(!paths.config_dir().as_os_str().is_empty());
        assert!(paths
            .config_file("settings.toml")
            .starts_with(paths.config_dir()));
        assert!(paths.data_file("notes.db").starts_with(paths.data_dir()));
        assert!(paths.cache_file("cache.bin").starts_with(paths.cache_dir()));
    }
}
