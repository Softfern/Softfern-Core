//! Themed dropdown selects backed by Iced's pick list.

use iced::widget::{overlay::menu, pick_list, pick_list::PickList};
use iced::{Background, Border, Padding, Shadow, Theme as IcedTheme, Vector};

use crate::theme::{RadiusToken, Space, TextRole, Theme};

/// Creates a themed dropdown for owned options.
///
/// The selected value is shown with its [`ToString`] representation. Continue
/// configuring the returned widget with methods such as `.placeholder(...)` or
/// `.width(...)`.
#[must_use]
pub fn dropdown<'a, T, Message>(
    theme: &Theme,
    options: Vec<T>,
    selected: Option<T>,
    on_selected: impl Fn(T) -> Message + 'a,
) -> PickList<'a, T, Vec<T>, T, Message>
where
    T: ToString + PartialEq + Clone + 'a,
    Message: Clone,
{
    let vertical_padding = ((theme.control_height(crate::theme::ControlSize::Medium)
        - theme.font_size(TextRole::Body))
        / 2.0)
        .max(0.0);

    pick_list(options, selected, on_selected)
        .padding(Padding::from([vertical_padding, theme.space(Space::Md)]))
        .text_size(theme.font_size(TextRole::Body))
        .font(theme.font(TextRole::Body))
        .style(field_style(theme))
        .menu_style(menu_style(theme))
}

fn field_style(
    theme: &Theme,
) -> impl Fn(&IcedTheme, pick_list::Status) -> pick_list::Style + 'static {
    let theme = theme.clone();

    move |_iced_theme, status| {
        let palette = theme.ui_palette();
        let (background, border_color) = match status {
            pick_list::Status::Active => (palette.surface, palette.border),
            pick_list::Status::Hovered => (palette.surface_hover, palette.border_strong),
            pick_list::Status::Opened { .. } => (palette.surface, palette.accent),
        };

        pick_list::Style {
            text_color: palette.text,
            placeholder_color: palette.text_muted,
            handle_color: palette.text_secondary,
            background: Background::Color(background),
            border: Border {
                color: border_color,
                width: if matches!(status, pick_list::Status::Opened { .. }) {
                    2.0
                } else {
                    1.0
                },
                radius: theme.radius(RadiusToken::Md).into(),
            },
        }
    }
}

fn menu_style(theme: &Theme) -> impl Fn(&IcedTheme) -> menu::Style + 'static {
    let theme = theme.clone();

    move |_iced_theme| {
        let palette = theme.ui_palette();

        menu::Style {
            background: Background::Color(palette.surface_elevated),
            border: Border {
                color: palette.border_strong,
                width: 1.0,
                radius: theme.radius(RadiusToken::Md).into(),
            },
            text_color: palette.text,
            selected_text_color: palette.accent,
            selected_background: Background::Color(palette.accent_subtle),
            shadow: Shadow {
                color: palette.shadow,
                offset: Vector::new(0.0, 4.0),
                blur_radius: 16.0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::dropdown;
    use crate::theme::Theme;

    #[derive(Debug, Clone, PartialEq)]
    enum Choice {
        Small,
        Large,
    }

    impl std::fmt::Display for Choice {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str(match self {
                Self::Small => "Small",
                Self::Large => "Large",
            })
        }
    }

    #[test]
    fn dropdown_builds() {
        #[allow(dead_code)]
        #[derive(Debug, Clone)]
        enum Message {
            Selected(Choice),
        }

        let _: iced::widget::PickList<'_, Choice, Vec<Choice>, Choice, Message> = dropdown(
            &Theme::light(),
            vec![Choice::Small, Choice::Large],
            Some(Choice::Small),
            Message::Selected,
        );
    }
}
