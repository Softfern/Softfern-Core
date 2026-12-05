//! Theme-aware single-line text inputs.

use iced::widget::{text_input as iced_text_input, TextInput};
use iced::{Background, Border, Padding, Theme as IcedTheme};

use crate::theme::{RadiusToken, Space, TextRole, Theme};

/// Creates a standard themed text input.
///
/// Continue configuring it with Iced methods such as `.on_input(...)`.
///
/// ```
/// use softfern_ui::text_input;
/// use softfern_ui::theme::Theme;
///
/// #[derive(Clone)]
/// enum Message {
///     NameChanged(String),
/// }
///
/// let mut name = String::new();
/// let input = text_input(&Theme::light(), "Display name", &name)
///     .on_input(Message::NameChanged);
/// ```
#[must_use]
pub fn text_input<'a, Message>(
    theme: &Theme,
    placeholder: &str,
    value: &str,
) -> TextInput<'a, Message>
where
    Message: Clone,
{
    let vertical_padding = ((theme.control_height(crate::theme::ControlSize::Medium)
        - theme.font_size(TextRole::Body))
        / 2.0)
        .max(0.0);

    iced_text_input(placeholder, value)
        .padding(Padding::from([vertical_padding, theme.space(Space::Md)]))
        .size(theme.font_size(TextRole::Body))
        .font(theme.font(TextRole::Body))
        .style(input_style(theme))
}

pub(crate) fn input_style(
    theme: &Theme,
) -> impl Fn(&IcedTheme, iced::widget::text_input::Status) -> iced::widget::text_input::Style + 'static
{
    let theme = theme.clone();

    move |_iced_theme, status| {
        let palette = theme.ui_palette();
        let focused = matches!(status, iced::widget::text_input::Status::Focused { .. });
        let disabled = matches!(status, iced::widget::text_input::Status::Disabled);
        let focused_border = theme.accessibility.focus_visible;

        let border_color = if disabled {
            palette.border
        } else if focused && focused_border {
            palette.accent
        } else {
            match status {
                iced::widget::text_input::Status::Hovered
                | iced::widget::text_input::Status::Focused { .. } => palette.border_strong,
                iced::widget::text_input::Status::Active
                | iced::widget::text_input::Status::Disabled => palette.border,
            }
        };

        iced::widget::text_input::Style {
            background: Background::Color(if disabled {
                palette.background_subtle
            } else {
                palette.surface
            }),
            border: Border {
                color: border_color,
                width: if focused && focused_border { 2.0 } else { 1.0 },
                radius: theme.radius(RadiusToken::Md).into(),
            },
            icon: palette.text_muted,
            placeholder: palette.text_muted,
            value: if disabled {
                palette.text_muted
            } else {
                palette.text
            },
            selection: palette.accent_subtle,
        }
    }
}

pub(crate) fn bare_input_style(
    theme: &Theme,
) -> impl Fn(&IcedTheme, iced::widget::text_input::Status) -> iced::widget::text_input::Style + 'static
{
    let theme = theme.clone();

    move |_iced_theme, _status| {
        let palette = theme.ui_palette();
        iced::widget::text_input::Style {
            background: Background::Color(iced::Color::TRANSPARENT),
            border: Border::default(),
            icon: palette.text_muted,
            placeholder: palette.text_muted,
            value: palette.text,
            selection: palette.accent_subtle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::text_input;
    use crate::theme::Theme;

    #[test]
    fn input_is_constructible() {
        let _: iced::widget::TextInput<'_, ()> = text_input(&Theme::light(), "Name", "");
    }
}
