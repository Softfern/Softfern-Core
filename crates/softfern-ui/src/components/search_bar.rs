//! A search field with a leading icon and optional clear action.

use iced::widget::{self, container, row, text_input as iced_text_input};
use iced::{Alignment, Border, Element, Length, Padding};
use softfern_icons::Icon;

use super::icon_button::icon_button;
use super::text_input::bare_input_style;
use crate::theme::{ControlSize, RadiusToken, Space, TextRole, Theme};

/// A themed search bar.
///
/// ```no_run
/// use softfern_ui::search_bar;
/// use softfern_ui::theme::Theme;
///
/// #[derive(Clone)]
/// enum Message {
///     QueryChanged(String),
///     Clear,
/// }
///
/// let query = String::from("fern");
/// let search = search_bar(&Theme::light(), &query)
///     .placeholder("Search notes")
///     .on_input(Message::QueryChanged)
///     .on_clear(Message::Clear);
/// ```
pub struct SearchBar<'a, Message> {
    theme: Theme,
    value: String,
    placeholder: String,
    on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    on_clear: Option<Message>,
    width: Length,
}

/// Creates a search bar for the given value.
#[must_use]
pub fn search_bar<'a, Message>(theme: &Theme, value: &str) -> SearchBar<'a, Message> {
    SearchBar {
        theme: theme.clone(),
        value: value.to_owned(),
        placeholder: "Search".into(),
        on_input: None,
        on_submit: None,
        on_clear: None,
        width: Length::Fill,
    }
}

impl<'a, Message> SearchBar<'a, Message> {
    /// Sets the placeholder text.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the callback invoked when the query changes.
    #[must_use]
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Box::new(on_input));
        self
    }

    /// Sets the message emitted when Enter is pressed.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// Adds a clear button message. The button is shown only when the field is
    /// non-empty.
    #[must_use]
    pub fn on_clear(mut self, message: Message) -> Self {
        self.on_clear = Some(message);
        self
    }

    /// Sets the width.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<'a, Message> From<SearchBar<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(search: SearchBar<'a, Message>) -> Self {
        let theme = search.theme;
        let palette = theme.ui_palette();
        let height = theme.control_height(ControlSize::Medium);
        let horizontal = theme.space(Space::Md);
        let icon_size = theme.control_icon_size(ControlSize::Small);

        let input = iced_text_input(&search.placeholder, &search.value)
            .width(Length::Fill)
            .padding(Padding::from(0))
            .size(theme.font_size(TextRole::Body))
            .font(theme.font(TextRole::Body))
            .on_input_maybe(search.on_input)
            .on_submit_maybe(search.on_submit)
            .style(bare_input_style(&theme));

        let mut content = row([
            Icon::view::<Message>(Icon::Search, icon_size, palette.text_muted),
            input.into(),
        ])
        .align_y(Alignment::Center)
        .spacing(theme.space(Space::Sm));

        if !search.value.is_empty() {
            if let Some(message) = search.on_clear {
                content = content.push(
                    icon_button(&theme, Icon::Close)
                        .size(ControlSize::Small)
                        .on_press(message),
                );
            }
        }

        container(content)
            .width(search.width)
            .height(Length::Fixed(height))
            .padding(Padding {
                top: 0.0,
                right: horizontal,
                bottom: 0.0,
                left: horizontal,
            })
            .align_y(Alignment::Center)
            .style(move |_iced_theme| widget::container::Style {
                background: Some(iced::Background::Color(palette.surface)),
                border: Border {
                    color: palette.border,
                    width: 1.0,
                    radius: theme.radius(RadiusToken::Pill).into(),
                },
                text_color: Some(palette.text),
                ..widget::container::Style::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::search_bar;
    use crate::theme::Theme;

    #[test]
    fn search_bar_builds() {
        #[allow(dead_code)]
        #[derive(Debug, Clone)]
        enum Message {
            Query(String),
            Clear,
        }

        let _: iced::Element<'_, Message> = search_bar(&Theme::light(), "ferns")
            .on_input(Message::Query)
            .on_clear(Message::Clear)
            .into();
    }
}
