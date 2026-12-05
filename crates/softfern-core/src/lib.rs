//! Shared foundations for lightweight, privacy-respecting desktop applications.
//!
//! `softfern-core` is a small compatibility crate that ties the Softfern Core
//! workspace together. The base crate contains application metadata and error
//! helpers; graphical, icon, and configuration modules are opt-in through
//! Cargo features.
//!
//! ```
//! use softfern_core::AppMetadata;
//!
//! let metadata = AppMetadata::new(
//!     "Example Notes",
//!     "1.2.0",
//!     "dev.example.notes",
//!     "Example Works",
//! )
//! .with_description("A small, local-first note taking application.")
//! .with_license("MIT");
//!
//! assert!(metadata.validate().is_ok());
//! ```
//!
//! # Feature flags
//!
//! - `ui`: theming and reusable [Iced](https://iced.rs) widgets.
//! - `icons`: the bundled Hugeicons Stroke Rounded icon set.
//! - `config`: typed JSON and TOML configuration management.
//! - `full`: enables all of the above.
//!
//! The default feature set is empty. No module performs network requests, and
//! the base crate does not depend on a graphical toolkit.
//!
//! # Privacy by design
//!
//! Softfern Core contains no telemetry, analytics, advertising, accounts, or
//! background network activity. Applications decide whether to add optional
//! network features.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod metadata;

pub use metadata::{AppMetadata, MetadataError};

#[cfg(feature = "ui")]
pub use softfern_ui as ui;

#[cfg(feature = "icons")]
pub use softfern_icons as icons;

#[cfg(feature = "config")]
pub use softfern_config as config;

/// The version of the Softfern Core library.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the version of the Softfern Core library.
#[must_use]
pub fn version() -> &'static str {
    VERSION
}

/// Converts application metadata into the data expected by the shared About
/// page.
///
/// This helper lives in the facade crate so that `softfern-ui` remains usable
/// on its own, without a dependency on `softfern-core`.
#[cfg(feature = "ui")]
#[must_use]
pub fn about_info(metadata: &AppMetadata) -> softfern_ui::AboutInfo {
    softfern_ui::AboutInfo::new(metadata.name.clone(), metadata.version.clone())
        .description(metadata.description.clone())
        .repository(metadata.repository.clone().unwrap_or_default())
        .license(metadata.license.clone())
        .organization(metadata.organization.clone())
        .identifier(metadata.identifier.clone())
        .copyright(metadata.copyright.clone())
}

#[cfg(test)]
mod tests {
    use super::VERSION;

    #[cfg(feature = "ui")]
    use super::{about_info, AppMetadata};

    #[test]
    fn version_is_populated() {
        assert!(!VERSION.is_empty());
    }

    #[cfg(feature = "ui")]
    #[test]
    fn metadata_maps_to_about_info() {
        let metadata = AppMetadata::new("Example", "0.1.0", "dev.example.app", "Example")
            .with_description("Description")
            .with_repository("https://example.dev/app")
            .with_license("MIT")
            .with_copyright("Copyright Example");

        let info = about_info(&metadata);

        assert_eq!(info.name, "Example");
        assert_eq!(info.version, "0.1.0");
        assert_eq!(info.description, "Description");
        assert_eq!(info.repository, "https://example.dev/app");
        assert_eq!(info.license, "MIT");
        assert_eq!(info.copyright, "Copyright Example");
    }
}
