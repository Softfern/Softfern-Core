//! Inline notifications and status messages.

use iced::widget::{column, container, row, Container};
use iced::{Alignment, Border, Length, Padding};
use softfern_icons::Icon;

use super::button::ButtonVariant;
use super::icon_button::icon_button;
use super::text;
use crate::theme::{RadiusToken, Space, Theme};

/// The semantic tone of a notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotificationKind {
    /// Neutral information.
    Info,
    /// A successful operation.
    Success,
    /// A caution that needs attention.
    Warning,
    /// An error or destructive result.
    Danger,
}

impl NotificationKind {
    fn icon(self) -> Icon {
        match self {
            Self::Info => Icon::Info,
            Self::Success => Icon::CheckCircle,
            Self::Warning | Self::Danger => Icon::Alert,
        }
    }
}

/// Builds a notification card.
///
/// ```no_run
/// use softfern_ui::notification::{notification, NotificationKind};
/// use softfern_ui::theme::Theme;
///
/// #[derive(Clone)]
/// enum Message {
///     Dismiss,
/// }
///
/// let element: iced::Element<'_, Message> = notification(
///     &Theme::light(),
///     NotificationKind::Success,
///     "Settings saved",
///     "Your preferences were written to disk.",
///     Some(Message::Dismiss),
/// )
/// .into();
/// ```
#[must_use]
pub fn notification<'a, Message>(
    theme: &Theme,
    kind: NotificationKind,
    title: impl Into<String>,
    message: impl Into<String>,
    on_dismiss: Option<Message>,
) -> Container<'a, Message>
where
    Message: Clone + 'a,
{
    let palette = theme.ui_palette();
    let (status_color, background) = match kind {
        NotificationKind::Info => (palette.info, palette.info_subtle),
        NotificationKind::Success => (palette.success, palette.success_subtle),
        NotificationKind::Warning => (palette.warning, palette.warning_subtle),
        NotificationKind::Danger => (palette.danger, palette.danger_subtle),
    };

    let text_column = column![
        text::body(theme, title.into()).font(theme.typography.semibold),
        text::body(theme, message.into()).color(palette.text_secondary),
    ]
    .spacing(theme.space(Space::Xs))
    .width(Length::Fill);

    let mut content = row![
        Icon::view::<Message>(
            kind.icon(),
            theme.control_icon_size(crate::theme::ControlSize::Medium),
            status_color,
        ),
        text_column,
    ]
    .spacing(theme.space(Space::Md))
    .align_y(Alignment::Start)
    .width(Length::Fill);

    if let Some(message) = on_dismiss {
        content = content.push(
            icon_button(theme, Icon::Close)
                .tooltip("Dismiss notification")
                .variant(ButtonVariant::Ghost)
                .on_press(message),
        );
    }

    let notification_theme = theme.clone();
    container(content)
        .width(Length::Fill)
        .padding(Padding::from([
            theme.space(Space::Md),
            theme.space(Space::Lg),
        ]))
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(background)),
            text_color: Some(notification_theme.ui_palette().text),
            border: Border {
                color: status_color,
                width: 1.0,
                radius: notification_theme.radius(RadiusToken::Md).into(),
            },
            ..iced::widget::container::Style::default()
        })
}

#[cfg(test)]
mod tests {
    use super::{notification, NotificationKind};
    use crate::theme::Theme;

    #[derive(Debug, Clone)]
    enum Message {
        Dismiss,
    }

    #[test]
    fn notification_builds() {
        let _: iced::widget::Container<'_, Message> = notification(
            &Theme::light(),
            NotificationKind::Warning,
            "Unsaved changes",
            "Your edits have not been written yet.",
            Some(Message::Dismiss),
        );
    }
}
