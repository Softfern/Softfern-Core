//! Modal dialogs and their panels.

use iced::widget::{column, container, row, stack};
use iced::{Alignment, Element, Length};

use super::button::ButtonVariant;
use super::icon_button::icon_button;
use super::text;
use crate::styles;
use crate::theme::{Space, Theme};
use softfern_icons::Icon;

/// Builds a dialog panel with a title, optional close button, and content.
///
/// Use [`modal`] to layer the panel over an existing view.
#[must_use]
pub fn dialog<'a, Message>(
    theme: &Theme,
    title: impl Into<String>,
    content: impl Into<Element<'a, Message>>,
    on_dismiss: Option<Message>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let panel_theme = theme.clone();
    let mut header = row![text::title(theme, title.into())]
        .width(Length::Fill)
        .align_y(Alignment::Center);

    if let Some(message) = on_dismiss {
        header = header.push(
            icon_button(theme, Icon::Close)
                .tooltip("Close dialog")
                .variant(ButtonVariant::Ghost)
                .on_press(message),
        );
    }

    container(
        column![header, content.into()]
            .spacing(theme.space(Space::Lg))
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .max_width(560.0 * theme.scale)
    .padding(theme.space(Space::Xl))
    .style(move |_iced_theme| styles::elevated(&panel_theme))
    .into()
}

/// Layers a dialog panel over the rest of the application with a dimmed
/// background.
///
/// The caller controls visibility by choosing whether to call this function.
/// The close button supplied to [`dialog`] is responsible for dismissal.
#[must_use]
pub fn modal<'a, Message: 'a>(
    theme: &Theme,
    base: impl Into<Element<'a, Message>>,
    panel: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let scrim_theme = theme.clone();

    stack![
        base.into(),
        container(panel.into())
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(theme.space(Space::Section))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(move |_iced_theme| styles::scrim(&scrim_theme))
    ]
    .into()
}
