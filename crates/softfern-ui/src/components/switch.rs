//! Themed on/off switches.

use iced::widget::{toggler as iced_toggler, toggler, Toggler};
use iced::{Background, Color, Theme as IcedTheme};

use crate::theme::{Space, TextRole, Theme};

/// Creates a themed switch with a text label.
///
/// Attach `.on_toggle(...)` to make it interactive.
#[must_use]
pub fn switch<'a, Message>(
    theme: &Theme,
    is_toggled: bool,
    label: impl Into<String>,
) -> Toggler<'a, Message>
where
    Message: Clone,
{
    iced_toggler(is_toggled)
        .label(label.into())
        .size(theme.control_height(crate::theme::ControlSize::Medium) * 0.58)
        .spacing(theme.space(Space::Sm))
        .text_size(theme.font_size(TextRole::Body))
        .font(theme.font(TextRole::Body))
        .style(switch_style(theme))
}

fn switch_style(theme: &Theme) -> impl Fn(&IcedTheme, toggler::Status) -> toggler::Style + 'static {
    let theme = theme.clone();

    move |_iced_theme, status| {
        let palette = theme.ui_palette();
        let (is_toggled, disabled, hovered) = match status {
            toggler::Status::Active { is_toggled } => (is_toggled, false, false),
            toggler::Status::Hovered { is_toggled } => (is_toggled, false, true),
            toggler::Status::Disabled { is_toggled } => (is_toggled, true, false),
        };

        let (track, knob, border) = if disabled {
            (palette.surface_active, palette.text_muted, palette.border)
        } else if is_toggled {
            (
                if hovered {
                    palette.accent_hover
                } else {
                    palette.accent
                },
                palette.text_on_accent,
                palette.accent,
            )
        } else {
            (
                if hovered {
                    palette.surface_active
                } else {
                    palette.background_subtle
                },
                palette.text,
                if hovered {
                    palette.border_strong
                } else {
                    palette.border
                },
            )
        };

        toggler::Style {
            background: Background::Color(track),
            background_border_width: 1.0,
            background_border_color: border,
            foreground: Background::Color(knob),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: Some(if disabled {
                palette.text_muted
            } else {
                palette.text
            }),
            border_radius: None,
            padding_ratio: 0.14,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::switch;
    use crate::theme::Theme;

    #[test]
    fn switch_builds() {
        #[allow(dead_code)]
        #[derive(Debug, Clone)]
        enum Message {
            Toggled(bool),
        }

        let _: iced::widget::Toggler<'_, Message> =
            switch(&Theme::dark(), true, "Reduce motion").on_toggle(Message::Toggled);
    }
}
