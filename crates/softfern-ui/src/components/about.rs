//! A reusable, brand-neutral About page.

use iced::widget::container::Style;
use iced::widget::{column, container, row, scrollable, Row};
use iced::{Alignment, Element, Length};

use super::text;
use crate::styles;
use crate::theme::{RadiusToken, Space, Theme};

/// Application information displayed by [`about_page`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AboutInfo {
    /// Application name.
    pub name: String,
    /// Application version.
    pub version: String,
    /// Short description.
    pub description: String,
    /// Public repository URL.
    pub repository: String,
    /// License name or identifier.
    pub license: String,
    /// Publisher or organization.
    pub organization: String,
    /// Reverse-domain application identifier.
    pub identifier: String,
    /// Copyright notice.
    pub copyright: String,
}

impl AboutInfo {
    /// Creates About information with a name and version.
    #[must_use]
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            ..Self::default()
        }
    }

    /// Sets the description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Sets the repository URL.
    #[must_use]
    pub fn repository(mut self, repository: impl Into<String>) -> Self {
        self.repository = repository.into();
        self
    }

    /// Sets the license.
    #[must_use]
    pub fn license(mut self, license: impl Into<String>) -> Self {
        self.license = license.into();
        self
    }

    /// Sets the organization.
    #[must_use]
    pub fn organization(mut self, organization: impl Into<String>) -> Self {
        self.organization = organization.into();
        self
    }

    /// Sets the application identifier.
    #[must_use]
    pub fn identifier(mut self, identifier: impl Into<String>) -> Self {
        self.identifier = identifier.into();
        self
    }

    /// Sets the copyright notice.
    #[must_use]
    pub fn copyright(mut self, copyright: impl Into<String>) -> Self {
        self.copyright = copyright.into();
        self
    }
}

/// Builds a responsive About page from application-provided information.
///
/// The page contains no Softfern branding and performs no network requests.
#[must_use]
pub fn about_page<'a, Message: 'a>(theme: &Theme, info: &AboutInfo) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let monogram = info
        .name
        .chars()
        .find(|character| !character.is_whitespace())
        .map(|character| character.to_uppercase().collect::<String>())
        .unwrap_or_default();

    let mark_theme = theme.clone();
    let mark = container(text::display(theme, monogram).color(palette.accent))
        .width(Length::Fixed(64.0 * theme.scale))
        .height(Length::Fixed(64.0 * theme.scale))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_iced_theme| Style {
            background: Some(iced::Background::Color(
                mark_theme.ui_palette().accent_subtle,
            )),
            border: iced::Border {
                color: mark_theme.ui_palette().accent,
                width: 1.0,
                radius: mark_theme.radius(RadiusToken::Lg).into(),
            },
            ..Style::default()
        });

    let identity = column![
        text::heading(theme, info.name.clone()),
        text::caption(theme, format!("Version {}", info.version)),
    ]
    .spacing(theme.space(Space::Xs));

    let header = row![mark, identity]
        .spacing(theme.space(Space::Lg))
        .align_y(Alignment::Center);

    let mut details = column![].spacing(theme.space(Space::Sm));

    if !info.description.is_empty() {
        details =
            details.push(text::body(theme, info.description.clone()).color(palette.text_secondary));
    }

    let mut metadata = column![].spacing(theme.space(Space::Sm));
    let mut has_metadata = false;

    for (label, value) in [
        ("Organization", info.organization.as_str()),
        ("License", info.license.as_str()),
        ("Repository", info.repository.as_str()),
        ("Identifier", info.identifier.as_str()),
    ] {
        if !value.is_empty() {
            metadata = metadata.push(info_row(theme, label, value));
            has_metadata = true;
        }
    }

    if has_metadata {
        let details_theme = theme.clone();
        details = details.push(
            container(metadata)
                .width(Length::Fill)
                .padding(theme.space(Space::Lg))
                .style(move |_iced_theme| styles::card(&details_theme)),
        );
    }

    if !info.copyright.is_empty() {
        details = details.push(text::caption(theme, info.copyright.clone()));
    }

    let content = column![header, details]
        .spacing(theme.space(Space::Xl))
        .width(Length::Fill);

    let page_theme = theme.clone();
    let inner = container(content)
        .width(Length::Fill)
        .max_width(680.0 * theme.scale)
        .padding(iced::Padding::from([
            theme.space(Space::Section),
            theme.space(Space::Section),
        ]));

    container(
        scrollable(container(inner).width(Length::Fill).center_x(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_iced_theme| styles::page(&page_theme))
    .into()
}

fn info_row<'a, Message: 'a>(theme: &Theme, label: &str, value: &str) -> Row<'a, Message> {
    let is_identifier = label == "Identifier";
    let value_text = if is_identifier {
        text::mono(theme, value.to_owned())
    } else {
        text::body(theme, value.to_owned())
    };

    row![
        container(text::caption(theme, label.to_owned())).width(Length::Fixed(116.0 * theme.scale)),
        value_text,
    ]
    .spacing(theme.space(Space::Md))
    .width(Length::Fill)
    .align_y(Alignment::Start)
}

#[cfg(test)]
mod tests {
    use super::{about_page, AboutInfo};
    use crate::theme::Theme;

    #[test]
    fn builder_assigns_fields() {
        let info = AboutInfo::new("Example", "1.0.0")
            .description("Description")
            .repository("https://example.dev")
            .license("MIT")
            .organization("Example")
            .identifier("dev.example.app")
            .copyright("Copyright Example");

        assert_eq!(info.name, "Example");
        assert_eq!(info.version, "1.0.0");
        assert_eq!(info.license, "MIT");
        assert_eq!(info.identifier, "dev.example.app");
    }

    #[test]
    fn about_page_builds() {
        let info = AboutInfo::new("Example", "1.0.0").description("Description");
        let _: iced::Element<'_, ()> = about_page(&Theme::dark(), &info);
    }
}
