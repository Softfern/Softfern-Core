//! Empty-state placeholders.

use iced::widget::{column, container};
use iced::{Alignment, Border, Element, Length};
use softfern_icons::Icon;

use super::text;
use crate::theme::{RadiusToken, Space, Theme};

/// Builds a centered empty state with an optional action.
///
/// ```no_run
/// use softfern_ui::empty_state::empty_state;
/// use softfern_ui::theme::Theme;
/// use softfern_icons::Icon;
///
/// let element: iced::Element<'_, ()> = empty_state(
///     &Theme::light(),
///     Icon::Note,
///     "No notes yet",
///     "Create your first note to get started.",
///     None,
/// );
/// ```
#[must_use]
pub fn empty_state<'a, Message: 'a>(
    theme: &Theme,
    icon: Icon,
    title: impl Into<String>,
    description: impl Into<String>,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let icon_theme = theme.clone();
    let icon_mark = container(Icon::view::<Message>(
        icon,
        32.0 * theme.scale,
        palette.accent,
    ))
    .width(Length::Fixed(64.0 * theme.scale))
    .height(Length::Fixed(64.0 * theme.scale))
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_iced_theme| iced::widget::container::Style {
        background: Some(iced::Background::Color(
            icon_theme.ui_palette().accent_subtle,
        )),
        border: Border {
            color: icon_theme.ui_palette().border,
            width: 1.0,
            radius: icon_theme.radius(RadiusToken::Pill).into(),
        },
        ..iced::widget::container::Style::default()
    });

    let mut content = column![
        icon_mark,
        text::title(theme, title.into())
            .width(Length::Fill)
            .align_x(Alignment::Center),
        text::body(theme, description.into())
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .color(palette.text_secondary),
    ]
    .spacing(theme.space(Space::Md))
    .width(Length::Fill)
    .align_x(Alignment::Center);

    if let Some(action) = action {
        content = content.push(action);
    }

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .max_width(480.0 * theme.scale)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(theme.space(Space::Section))
        .into()
}
