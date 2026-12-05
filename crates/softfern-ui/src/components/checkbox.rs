//! Themed checkboxes.

use iced::widget::{checkbox as iced_checkbox, Checkbox};
use iced::{Background, Border, Color, Theme as IcedTheme};

use crate::theme::{RadiusToken, Space, TextRole, Theme};

/// Creates a themed checkbox with a text label.
///
/// Attach `.on_toggle(...)` to make it interactive.
#[must_use]
pub fn checkbox<'a, Message>(
    theme: &Theme,
    is_checked: bool,
    label: impl Into<String>,
) -> Checkbox<'a, Message>
where
    Message: Clone,
{
    iced_checkbox(is_checked)
        .label(label.into())
        .size(theme.control_icon_size(crate::theme::ControlSize::Medium))
        .spacing(theme.space(Space::Sm))
        .text_size(theme.font_size(TextRole::Body))
        .font(theme.font(TextRole::Body))
        .style(checkbox_style(theme))
}

fn checkbox_style(
    theme: &Theme,
) -> impl Fn(&IcedTheme, iced::widget::checkbox::Status) -> iced::widget::checkbox::Style + 'static
{
    let theme = theme.clone();

    move |_iced_theme, status| {
        let palette = theme.ui_palette();
        let (is_checked, disabled, hovered) = match status {
            iced::widget::checkbox::Status::Active { is_checked } => (is_checked, false, false),
            iced::widget::checkbox::Status::Hovered { is_checked } => (is_checked, false, true),
            iced::widget::checkbox::Status::Disabled { is_checked } => (is_checked, true, false),
        };

        let (background, border_color, icon_color) = if disabled {
            if is_checked {
                (palette.surface_active, palette.border, palette.text_muted)
            } else {
                (
                    palette.background_subtle,
                    palette.border,
                    Color::TRANSPARENT,
                )
            }
        } else if is_checked {
            (
                if hovered {
                    palette.accent_hover
                } else {
                    palette.accent
                },
                palette.accent,
                palette.text_on_accent,
            )
        } else {
            (
                if hovered {
                    palette.surface_hover
                } else {
                    palette.surface
                },
                if hovered {
                    palette.border_strong
                } else {
                    palette.border
                },
                Color::TRANSPARENT,
            )
        };

        iced::widget::checkbox::Style {
            background: Background::Color(background),
            icon_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: theme.radius(RadiusToken::Sm).into(),
            },
            text_color: Some(if disabled {
                palette.text_muted
            } else {
                palette.text
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::checkbox;
    use crate::theme::Theme;

    #[test]
    fn checkbox_builds() {
        #[allow(dead_code)]
        #[derive(Debug, Clone)]
        enum Message {
            Toggled(bool),
        }

        let _: iced::widget::Checkbox<'_, Message> =
            checkbox(&Theme::light(), true, "Remember me").on_toggle(Message::Toggled);
    }
}
