//! Settings page composition helpers.

use iced::widget::container::Style;
use iced::widget::{column, container, row, scrollable, Row};
use iced::{Alignment, Element, Length};

use super::text;
use crate::styles;
use crate::theme::{Space, Theme};

/// Builds a scrollable settings page with a heading and description.
#[must_use]
pub fn settings_page<'a, Message: 'a>(
    theme: &Theme,
    title: impl Into<String>,
    description: impl Into<String>,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let page_theme = theme.clone();
    let content = column![
        text::heading(theme, title.into()),
        text::body(theme, description.into()).color(theme.ui_palette().text_secondary),
        content.into(),
    ]
    .spacing(theme.space(Space::Lg))
    .width(Length::Fill);

    let body = container(content)
        .width(Length::Fill)
        .max_width(840.0 * theme.scale)
        .padding(iced::Padding::from([
            theme.space(Space::Section),
            theme.space(Space::Section),
        ]));

    container(
        scrollable(container(body).width(Length::Fill).center_x(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_iced_theme| styles::page(&page_theme))
    .into()
}

/// A card containing a titled settings section.
#[must_use]
pub fn settings_section<'a, Message: 'a>(
    theme: &Theme,
    title: impl Into<String>,
    description: impl Into<String>,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let section_theme = theme.clone();
    let header = column![
        text::title(theme, title.into()),
        text::caption(theme, description.into()),
    ]
    .spacing(theme.space(Space::Xs));

    container(
        column![header, content.into()]
            .spacing(theme.space(Space::Lg))
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(theme.space(Space::Xl))
    .style(move |_iced_theme| styles::card(&section_theme))
    .into()
}

/// A label-and-control row for use inside a settings section.
#[must_use]
pub fn setting_row<'a, Message: 'a>(
    theme: &Theme,
    title: impl Into<String>,
    description: impl Into<String>,
    control: impl Into<Element<'a, Message>>,
) -> Row<'a, Message> {
    let labels = column![
        text::body(theme, title.into()),
        text::caption(theme, description.into()),
    ]
    .spacing(theme.space(Space::Xs))
    .width(Length::Fill);

    row![labels, control.into()]
        .width(Length::Fill)
        .spacing(theme.space(Space::Lg))
        .align_y(Alignment::Center)
}

/// Returns the default settings card style, for composing custom sections.
#[must_use]
pub fn section_style(theme: &Theme) -> Style {
    styles::card(theme)
}

#[cfg(test)]
mod tests {
    use super::{setting_row, settings_page, settings_section};
    use crate::theme::Theme;

    #[test]
    fn settings_helpers_build() {
        let theme = Theme::light();
        let row = setting_row(&theme, "Theme", "Choose a color mode", "control");
        let section = settings_section(&theme, "Appearance", "Visual settings", row);
        let _: iced::Element<'_, ()> =
            settings_page(&theme, "Settings", "Customize the application", section);
    }
}
