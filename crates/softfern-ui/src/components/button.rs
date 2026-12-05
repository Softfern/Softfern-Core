//! Text buttons with semantic variants.

use iced::widget::{self, button as iced_button, container, Button as IcedButton, Row};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Theme as IcedTheme,
    Vector,
};
use softfern_icons::Icon;

use crate::theme::{mix, readable_text, ControlSize, RadiusToken, Space, TextRole, Theme};

/// The visual role of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonVariant {
    /// A prominent action, usually one per view.
    Primary,
    /// A standard bordered action. This is the default.
    #[default]
    Secondary,
    /// A quiet action without a persistent background.
    Ghost,
    /// A destructive action.
    Danger,
}

/// A themed text button.
///
/// Convert it into an Iced element with `.into()` or return it from a view
/// function directly after implementing `From` conversion.
///
/// ```
/// use softfern_ui::button;
/// use softfern_ui::theme::Theme;
///
/// #[derive(Clone)]
/// enum Message {
///     Save,
/// }
///
/// fn view(theme: &Theme) -> iced::Element<'_, Message> {
///     button(theme, "Save")
///         .variant(softfern_ui::ButtonVariant::Primary)
///         .on_press(Message::Save)
///         .into()
/// }
/// ```
pub struct Button<Message> {
    theme: Theme,
    label: String,
    icon: Option<Icon>,
    variant: ButtonVariant,
    size: ControlSize,
    width: Option<Length>,
    on_press: Option<Message>,
}

/// Creates a themed button with a text label.
#[must_use]
pub fn button<Message>(theme: &Theme, label: impl Into<String>) -> Button<Message> {
    Button {
        theme: theme.clone(),
        label: label.into(),
        icon: None,
        variant: ButtonVariant::Secondary,
        size: ControlSize::Medium,
        width: None,
        on_press: None,
    }
}

impl<Message> Button<Message> {
    /// Sets the visual variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Adds a leading icon.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the control size.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the button width.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Makes the button fill its available width.
    #[must_use]
    pub fn fill_width(self) -> Self {
        self.width(Length::Fill)
    }

    /// Sets the message emitted when pressed.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Sets an optional press message. `None` renders the disabled state.
    #[must_use]
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    /// Disables the button.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.on_press = None;
        self
    }
}

impl<'a, Message> From<Button<Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(button: Button<Message>) -> Self {
        let theme = button.theme;
        let enabled = button.on_press.is_some();
        let text_color = content_color(&theme, button.variant, enabled);
        let icon_size = theme.control_icon_size(button.size);
        let line_height = theme.font_size(TextRole::Label).max(icon_size).max(1.0);
        let height = theme.control_height(button.size);
        let vertical_padding = ((height - line_height) / 2.0).max(0.0);
        let horizontal_padding = match button.size {
            ControlSize::Small => theme.space(Space::Md),
            ControlSize::Medium => theme.space(Space::Lg),
            ControlSize::Large => theme.space(Space::Xl),
        };

        let mut content = Row::new()
            .align_y(Alignment::Center)
            .spacing(theme.space(Space::Sm));

        if let Some(icon) = button.icon {
            content = content.push(Icon::view::<Message>(icon, icon_size, text_color));
        }

        if !button.label.is_empty() {
            content = content.push(
                widget::text(button.label)
                    .size(theme.font_size(TextRole::Label))
                    .font(theme.font(TextRole::Label))
                    .color(text_color),
            );
        }

        let style = button_style(&theme, button.variant);
        let width = button.width.unwrap_or(Length::Shrink);

        let content: Element<'a, Message> = content.into();
        let content = container(content)
            .height(Length::Fill)
            .align_y(Alignment::Center);

        IcedButton::new(content)
            .width(width)
            .height(Length::Fixed(height))
            .padding(Padding::from([vertical_padding, horizontal_padding]))
            .on_press_maybe(button.on_press)
            .style(style)
            .into()
    }
}

pub(crate) fn content_color(theme: &Theme, variant: ButtonVariant, enabled: bool) -> Color {
    let palette = theme.ui_palette();

    if !enabled {
        return palette.text_muted;
    }

    match variant {
        ButtonVariant::Primary => palette.text_on_accent,
        ButtonVariant::Secondary => palette.text,
        ButtonVariant::Ghost => palette.text_secondary,
        ButtonVariant::Danger => readable_text(palette.danger),
    }
}

#[allow(clippy::if_not_else)] // Disabled styling is handled first because it overrides every variant.
pub(crate) fn button_style(
    theme: &Theme,
    variant: ButtonVariant,
) -> impl Fn(&IcedTheme, iced_button::Status) -> iced_button::Style + 'static {
    let theme = theme.clone();

    move |_iced_theme, status| {
        let palette = theme.ui_palette();
        let radius = theme.radius(RadiusToken::Md);
        let enabled = !matches!(status, iced_button::Status::Disabled);
        let text_color = content_color(&theme, variant, enabled);

        let (background, border_color, border_width, shadow) = if !enabled {
            let background = match variant {
                ButtonVariant::Ghost => None,
                ButtonVariant::Primary | ButtonVariant::Secondary | ButtonVariant::Danger => {
                    Some(Background::Color(palette.surface_hover))
                }
            };
            (
                background,
                if variant == ButtonVariant::Secondary {
                    palette.border
                } else {
                    Color::TRANSPARENT
                },
                1.0,
                Shadow::default(),
            )
        } else {
            match variant {
                ButtonVariant::Primary => {
                    let color = match status {
                        iced_button::Status::Hovered => palette.accent_hover,
                        iced_button::Status::Pressed => palette.accent_pressed,
                        iced_button::Status::Active | iced_button::Status::Disabled => {
                            palette.accent
                        }
                    };
                    (
                        Some(Background::Color(color)),
                        Color::TRANSPARENT,
                        0.0,
                        Shadow {
                            color: palette.shadow,
                            offset: Vector::new(0.0, 1.0),
                            blur_radius: 4.0,
                        },
                    )
                }
                ButtonVariant::Secondary => {
                    let color = match status {
                        iced_button::Status::Hovered => palette.surface_hover,
                        iced_button::Status::Pressed => palette.surface_active,
                        iced_button::Status::Active | iced_button::Status::Disabled => {
                            palette.surface
                        }
                    };
                    (
                        Some(Background::Color(color)),
                        palette.border,
                        1.0,
                        Shadow::default(),
                    )
                }
                ButtonVariant::Ghost => {
                    let background = match status {
                        iced_button::Status::Hovered => {
                            Some(Background::Color(palette.surface_hover))
                        }
                        iced_button::Status::Pressed => {
                            Some(Background::Color(palette.surface_active))
                        }
                        iced_button::Status::Active | iced_button::Status::Disabled => None,
                    };
                    (background, Color::TRANSPARENT, 0.0, Shadow::default())
                }
                ButtonVariant::Danger => {
                    let color = match status {
                        iced_button::Status::Hovered => mix(palette.danger, Color::BLACK, 0.10),
                        iced_button::Status::Pressed => mix(palette.danger, Color::BLACK, 0.20),
                        iced_button::Status::Active | iced_button::Status::Disabled => {
                            palette.danger
                        }
                    };
                    (
                        Some(Background::Color(color)),
                        Color::TRANSPARENT,
                        0.0,
                        Shadow::default(),
                    )
                }
            }
        };

        iced_button::Style {
            background,
            text_color,
            border: Border {
                color: border_color,
                width: border_width,
                radius: radius.into(),
            },
            shadow,
            ..iced_button::Style::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{button, ButtonVariant};
    use crate::theme::Theme;

    #[derive(Debug, Clone, PartialEq)]
    enum Message {
        Pressed,
    }

    #[test]
    fn builder_stores_press_message() {
        let _: iced::Element<'_, Message> = button(&Theme::light(), "Save")
            .variant(ButtonVariant::Primary)
            .on_press(Message::Pressed)
            .into();
    }

    #[test]
    fn disabled_button_has_no_message() {
        let button = button::<Message>(&Theme::light(), "Disabled").disabled();
        let _: iced::Element<'_, Message> = button.into();
    }
}
