//! Tooltips for contextual help.

use iced::widget::{self, tooltip as iced_tooltip};
use iced::{Element, Theme as IcedTheme};

use crate::styles;
use crate::theme::{MotionToken, TextRole, Theme};

/// Where a tooltip appears relative to its content.
pub use iced::widget::tooltip::Position;

/// Wraps content in a themed tooltip.
///
/// ```
/// use softfern_ui::tooltip::tooltip;
/// use softfern_ui::theme::Theme;
///
/// #[derive(Clone)]
/// enum Message {}
///
/// let content = iced::widget::text("Hover me");
/// let element: iced::Element<'_, Message> =
///     tooltip(&Theme::light(), content, "Helpful explanation", None);
/// ```
#[must_use]
pub fn tooltip<'a, Message>(
    theme: &Theme,
    content: impl Into<Element<'a, Message>>,
    label: impl Into<String>,
    position: Option<Position>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let theme = theme.clone();
    let bubble_theme = theme.clone();
    let text = widget::text(label.into())
        .size(theme.font_size(TextRole::Caption))
        .font(theme.font(TextRole::Caption))
        .color(theme.ui_palette().text);

    iced_tooltip(content, text, position.unwrap_or(Position::Top))
        .gap(theme.space(crate::theme::Space::Xs))
        .padding(theme.space(crate::theme::Space::Sm))
        .delay(theme.animation(MotionToken::Fast))
        .style(move |_iced_theme: &IcedTheme| styles::tooltip(&bubble_theme))
        .into()
}
