//! Square icon-only buttons with optional tooltips.

use iced::widget::{self, container, tooltip, Button as IcedButton};
use iced::{Element, Length, Padding};
use softfern_icons::Icon;

use super::button::{button_style, content_color, ButtonVariant};
use crate::styles;
use crate::theme::{ControlSize, Space, TextRole, Theme};

/// A themed square button containing only an icon.
///
/// A tooltip is strongly recommended whenever the icon's meaning is not
/// obvious; it also acts as a visible label for mouse users.
pub struct IconButton<Message> {
    theme: Theme,
    icon: Icon,
    variant: ButtonVariant,
    size: ControlSize,
    tooltip: Option<String>,
    on_press: Option<Message>,
}

/// Creates an icon-only button.
#[must_use]
pub fn icon_button<Message>(theme: &Theme, icon: Icon) -> IconButton<Message> {
    IconButton {
        theme: theme.clone(),
        icon,
        variant: ButtonVariant::Ghost,
        size: ControlSize::Medium,
        tooltip: None,
        on_press: None,
    }
}

impl<Message> IconButton<Message> {
    /// Sets the visual variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the control size.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Adds a descriptive tooltip.
    #[must_use]
    pub fn tooltip(mut self, label: impl Into<String>) -> Self {
        self.tooltip = Some(label.into());
        self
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

impl<'a, Message> From<IconButton<Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(button: IconButton<Message>) -> Self {
        let theme = button.theme;
        let enabled = button.on_press.is_some();
        let color = content_color(&theme, button.variant, enabled);
        let icon_size = theme.control_icon_size(button.size);
        let dimension = theme.control_height(button.size);

        let icon = Icon::view::<Message>(button.icon, icon_size, color);
        let content = container(icon).center(Length::Fill);
        let style = button_style(&theme, button.variant);

        let base: Element<'a, Message> = IcedButton::new(content)
            .width(Length::Fixed(dimension))
            .height(Length::Fixed(dimension))
            .padding(Padding::from(0))
            .on_press_maybe(button.on_press)
            .style(style)
            .into();

        let Some(label) = button.tooltip else {
            return base;
        };

        let tooltip_theme = theme.clone();
        let text = widget::text(label)
            .size(theme.font_size(TextRole::Caption))
            .font(theme.font(TextRole::Caption))
            .color(theme.ui_palette().text);

        tooltip(base, text, iced::widget::tooltip::Position::Top)
            .gap(theme.space(Space::Xs))
            .padding(theme.space(Space::Sm))
            .delay(theme.animation(crate::theme::MotionToken::Fast))
            .style(move |_iced_theme| styles::tooltip(&tooltip_theme))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::icon_button;
    use crate::theme::Theme;
    use softfern_icons::Icon;

    #[derive(Debug, Clone)]
    enum Message {
        Pressed,
    }

    #[test]
    fn icon_button_builds_with_tooltip() {
        let _: iced::Element<'_, Message> = icon_button(&Theme::light(), Icon::Settings)
            .tooltip("Settings")
            .on_press(Message::Pressed)
            .into();
    }
}
