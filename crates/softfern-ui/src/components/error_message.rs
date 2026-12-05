//! Inline error messages with optional recovery actions.

use iced::widget::{column, container, row};
use iced::{Alignment, Border, Element, Length};
use softfern_icons::Icon;

use super::text;
use crate::theme::{RadiusToken, Space, Theme};

/// Builds a destructive-toned error message.
#[must_use]
pub fn error_message<'a, Message: 'a>(
    theme: &Theme,
    title: impl Into<String>,
    message: impl Into<String>,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let error_theme = theme.clone();
    let body = column![
        text::body(theme, title.into()).font(theme.typography.semibold),
        text::body(theme, message.into()).color(palette.text_secondary),
    ]
    .spacing(theme.space(Space::Xs))
    .width(Length::Fill);

    let mut content = row![
        Icon::view::<Message>(Icon::Alert, 20.0 * theme.scale, palette.danger),
        body,
    ]
    .spacing(theme.space(Space::Md))
    .align_y(Alignment::Start)
    .width(Length::Fill);

    if let Some(action) = action {
        content = content.push(action);
    }

    container(content)
        .width(Length::Fill)
        .padding(theme.space(Space::Lg))
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(
                error_theme.ui_palette().danger_subtle,
            )),
            text_color: Some(error_theme.ui_palette().text),
            border: Border {
                color: error_theme.ui_palette().danger,
                width: 1.0,
                radius: error_theme.radius(RadiusToken::Md).into(),
            },
            ..iced::widget::container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::error_message;
    use crate::theme::Theme;

    #[test]
    fn error_message_builds() {
        let _: iced::Element<'_, ()> = error_message(
            &Theme::light(),
            "Could not save",
            "The file is read-only.",
            None,
        );
    }
}
