//! Data-driven context menus.

use iced::widget::{self, container, mouse_area, row, space, stack, Button as IcedButton, Column};
use iced::{Alignment, Element, Length, Padding, Point};
use softfern_icons::Icon;

use super::button::{button_style, ButtonVariant};
use crate::styles;
use crate::theme::{ControlSize, Space, TextRole, Theme};

/// One selectable context-menu action.
pub struct ContextMenuItem<Message> {
    label: String,
    icon: Option<Icon>,
    shortcut: Option<String>,
    message: Message,
    danger: bool,
    disabled: bool,
}

impl<Message> ContextMenuItem<Message> {
    /// Creates an enabled action.
    #[must_use]
    pub fn new(label: impl Into<String>, message: Message) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            message,
            danger: false,
            disabled: false,
        }
    }

    /// Adds a leading icon.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds a right-aligned keyboard shortcut label.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Marks the action as destructive.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Disables the action.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// A floating context-menu panel.
pub struct ContextMenu<Message> {
    theme: Theme,
    items: Vec<ContextMenuItem<Message>>,
    width: f32,
}

/// Creates a context-menu panel from a list of actions.
#[must_use]
pub fn context_menu<Message>(
    theme: &Theme,
    items: Vec<ContextMenuItem<Message>>,
) -> ContextMenu<Message> {
    ContextMenu {
        theme: theme.clone(),
        items,
        width: 232.0,
    }
}

impl<Message> ContextMenu<Message> {
    /// Sets the unscaled panel width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl<'a, Message> From<ContextMenu<Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(menu: ContextMenu<Message>) -> Self {
        let theme = menu.theme;
        let palette = theme.ui_palette();
        let panel_theme = theme.clone();
        let mut items: Column<'a, Message> = Column::new()
            .spacing(theme.space(Space::Xs) / 2.0)
            .width(Length::Fill);

        for item in menu.items {
            let enabled = !item.disabled;
            let color = if !enabled {
                palette.text_muted
            } else if item.danger {
                palette.danger
            } else {
                palette.text
            };

            let mut content = row![]
                .width(Length::Fill)
                .align_y(Alignment::Center)
                .spacing(theme.space(Space::Sm));

            if let Some(icon) = item.icon {
                content = content.push(Icon::view::<Message>(
                    icon,
                    theme.control_icon_size(ControlSize::Small),
                    color,
                ));
            }

            content = content.push(
                widget::text(item.label)
                    .size(theme.font_size(TextRole::Body))
                    .font(theme.font(TextRole::Body))
                    .color(color),
            );
            content = content.push(space::horizontal());

            if let Some(shortcut) = item.shortcut {
                content = content.push(
                    widget::text(shortcut)
                        .size(theme.font_size(TextRole::Caption))
                        .font(theme.typography.monospace)
                        .color(palette.text_muted),
                );
            }

            let action = enabled.then_some(item.message);
            let style = button_style(&theme, ButtonVariant::Ghost);
            let button = IcedButton::new(container(content).width(Length::Fill))
                .width(Length::Fill)
                .padding(Padding::from([
                    theme.space(Space::Sm),
                    theme.space(Space::Md),
                ]))
                .on_press_maybe(action)
                .style(style);

            items = items.push(button);
        }

        container(items)
            .width(Length::Fixed(menu.width * theme.scale))
            .padding(theme.space(Space::Xs))
            .style(move |_iced_theme| styles::elevated(&panel_theme))
            .into()
    }
}

/// Layers a context-menu panel at a window position.
///
/// The caller tracks the right-click position in application state, usually
/// with `mouse_area::on_move` and `mouse_area::on_right_press`. Any click in the
/// overlay dismisses the menu, including a click on an action. The position is
/// not clamped automatically; clamp it to the window bounds before calling
/// this function.
#[must_use]
pub fn context_menu_layer<'a, Message>(
    base: impl Into<Element<'a, Message>>,
    menu: impl Into<Element<'a, Message>>,
    position: Point,
    on_dismiss: Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let layer = mouse_area(
        container(menu)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: position.y,
                right: 0.0,
                bottom: 0.0,
                left: position.x,
            })
            .align_x(Alignment::Start)
            .align_y(Alignment::Start),
    )
    .on_press(on_dismiss);

    stack![base.into(), layer].into()
}

#[cfg(test)]
mod tests {
    use super::{context_menu, context_menu_layer, ContextMenuItem};
    use crate::theme::Theme;
    use softfern_icons::Icon;

    #[derive(Debug, Clone)]
    enum Message {
        Copy,
        Delete,
        Dismiss,
    }

    #[test]
    fn context_menu_builds() {
        let menu = context_menu(
            &Theme::light(),
            vec![
                ContextMenuItem::new("Copy", Message::Copy).icon(Icon::Copy),
                ContextMenuItem::new("Delete", Message::Delete)
                    .icon(Icon::Trash)
                    .shortcut("Del")
                    .danger(),
            ],
        );

        let _: iced::Element<'_, Message> = menu.into();
    }

    #[test]
    fn overlay_builds() {
        let base = iced::widget::text("Content");
        let menu = context_menu(
            &Theme::dark(),
            vec![ContextMenuItem::new("Copy", Message::Copy)],
        );

        let _: iced::Element<'_, Message> =
            context_menu_layer(base, menu, iced::Point::new(32.0, 48.0), Message::Dismiss);
    }
}
