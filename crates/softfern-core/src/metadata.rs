//! Brand-neutral application metadata.

use std::fmt;

/// Human-readable information about an application.
///
/// All values are supplied by the consuming application. Softfern Core never
/// injects its own name, repository, or version into application metadata.
///
/// ```
/// use softfern_core::AppMetadata;
///
/// let metadata = AppMetadata::new(
///     "Acme Writer",
///     "0.4.2",
///     "com.acme.writer",
///     "Acme Software",
/// )
/// .with_description("A focused desktop writing tool.")
/// .with_license("MIT")
/// .with_copyright("Copyright 2026 Acme Software");
///
/// assert_eq!(metadata.display_name(), "Acme Writer 0.4.2");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppMetadata {
    /// The application name shown to users.
    pub name: String,
    /// The application version. Semantic versions are recommended.
    pub version: String,
    /// A short description of the application.
    pub description: String,
    /// The public source repository, if one exists.
    pub repository: Option<String>,
    /// The license identifier or a short license name.
    pub license: String,
    /// A reverse-domain application identifier, such as `com.example.notes`.
    pub identifier: String,
    /// The organization or individual that publishes the application.
    pub organization: String,
    /// Copyright information for the About page.
    pub copyright: String,
}

impl AppMetadata {
    /// Creates metadata with the required identity fields.
    ///
    /// Optional display fields default to empty values and can be set with the
    /// `with_*` methods.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        identifier: impl Into<String>,
        organization: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            description: String::new(),
            repository: None,
            license: String::new(),
            identifier: identifier.into(),
            organization: organization.into(),
            copyright: String::new(),
        }
    }

    /// Sets the application description.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Sets the public source repository URL.
    #[must_use]
    pub fn with_repository(mut self, repository: impl Into<String>) -> Self {
        self.repository = Some(repository.into());
        self
    }

    /// Sets the license display name.
    #[must_use]
    pub fn with_license(mut self, license: impl Into<String>) -> Self {
        self.license = license.into();
        self
    }

    /// Sets the copyright notice.
    #[must_use]
    pub fn with_copyright(mut self, copyright: impl Into<String>) -> Self {
        self.copyright = copyright.into();
        self
    }

    /// Sets the organization name.
    #[must_use]
    pub fn with_organization(mut self, organization: impl Into<String>) -> Self {
        self.organization = organization.into();
        self
    }

    /// Sets the reverse-domain application identifier.
    #[must_use]
    pub fn with_identifier(mut self, identifier: impl Into<String>) -> Self {
        self.identifier = identifier.into();
        self
    }

    /// Returns `"name version"` for compact display.
    #[must_use]
    pub fn display_name(&self) -> String {
        format!("{} {}", self.name, self.version)
    }

    /// Validates required fields and the application identifier.
    ///
    /// Description, license, and copyright are deliberately optional so the
    /// same metadata type can serve early prototypes and established
    /// applications.
    pub fn validate(&self) -> Result<(), MetadataError> {
        for (field, value) in [
            ("name", self.name.as_str()),
            ("version", self.version.as_str()),
            ("identifier", self.identifier.as_str()),
            ("organization", self.organization.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(MetadataError::EmptyField(field));
            }
        }

        validate_identifier(&self.identifier)?;

        Ok(())
    }
}

/// An error produced while validating [`AppMetadata`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MetadataError {
    /// A required metadata field is empty.
    #[error("application metadata field `{0}` must not be empty")]
    EmptyField(&'static str),
    /// The application identifier is not a usable reverse-domain identifier.
    #[error(
        "application identifier `{0}` must contain at least two dot-separated segments \
         using ASCII letters, digits, and hyphens"
    )]
    InvalidIdentifier(String),
}

fn validate_identifier(identifier: &str) -> Result<(), MetadataError> {
    let valid = identifier.split('.').count() >= 2
        && identifier.split('.').all(|segment| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '-')
        });

    if valid {
        Ok(())
    } else {
        Err(MetadataError::InvalidIdentifier(identifier.to_owned()))
    }
}

impl fmt::Display for AppMetadata {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.display_name())
    }
}

#[cfg(test)]
mod tests {
    use super::{AppMetadata, MetadataError};

    #[test]
    fn validates_reverse_domain_identifier() {
        let metadata = AppMetadata::new("Notes", "1.0.0", "dev.example.notes", "Example");
        assert_eq!(metadata.validate(), Ok(()));
    }

    #[test]
    fn rejects_missing_required_fields() {
        let metadata = AppMetadata::new("", "1.0.0", "dev.example.notes", "Example");
        assert_eq!(metadata.validate(), Err(MetadataError::EmptyField("name")));
    }

    #[test]
    fn rejects_invalid_identifiers() {
        for identifier in ["notes", "dev..notes", "dev.example.notes!", ".notes"] {
            let metadata = AppMetadata::new("Notes", "1.0.0", identifier, "Example");
            assert!(matches!(
                metadata.validate(),
                Err(MetadataError::InvalidIdentifier(_))
            ));
        }
    }

    #[test]
    fn formats_display_name() {
        let metadata = AppMetadata::new("Notes", "1.2.3", "dev.example.notes", "Example");
        assert_eq!(metadata.display_name(), "Notes 1.2.3");
        assert_eq!(metadata.to_string(), "Notes 1.2.3");
    }
}
