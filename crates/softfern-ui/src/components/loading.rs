//! Loading indicators.

use iced::widget::{column, progress_bar, row};
use iced::{Alignment, Background, Border, Element, Length};
use softfern_icons::Icon;

use super::text;
use crate::theme::{RadiusToken, Space, Theme};

/// Builds a loading indicator with optional determinate progress.
///
/// Without a progress value this is a static, non-animated indicator. Iced
/// applications that want continuous motion can drive a progress value or an
/// icon rotation from their own subscription.
#[must_use]
pub fn loading_indicator<'a, Message: 'a>(
    theme: &Theme,
    label: impl Into<String>,
    progress: Option<f32>,
) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let label = label.into();
    let icon = Icon::view::<Message>(
        Icon::Loading,
        theme.control_icon_size(crate::theme::ControlSize::Large),
        palette.accent,
    );

    let mut content = column![]
        .spacing(theme.space(Space::Sm))
        .width(Length::Fill);

    content = content.push(
        row![icon, text::body(theme, label).font(theme.typography.medium),]
            .spacing(theme.space(Space::Md))
            .align_y(Alignment::Center),
    );

    if let Some(progress) = progress {
        let progress = progress.clamp(0.0, 1.0);
        let percent = format!("{}%", (progress * 100.0).round() as u32);
        let progress_theme = theme.clone();

        content = content.push(
            progress_bar(0.0..=1.0, progress)
                .length(Length::Fill)
                .girth(Length::Fixed(6.0 * theme.scale))
                .style(move |_iced_theme| {
                    let palette = progress_theme.ui_palette();
                    iced::widget::progress_bar::Style {
                        background: Background::Color(palette.surface_active),
                        bar: Background::Color(palette.accent),
                        border: Border {
                            color: palette.border,
                            width: 0.0,
                            radius: progress_theme.radius(RadiusToken::Pill).into(),
                        },
                    }
                }),
        );
        content = content.push(text::caption(theme, percent));
    }

    content.into()
}

#[cfg(test)]
mod tests {
    use super::loading_indicator;
    use crate::theme::Theme;

    #[test]
    fn determinate_and_indeterminate_build() {
        let _: iced::Element<'_, ()> =
            loading_indicator(&Theme::light(), "Loading notes", Some(0.5));
        let _: iced::Element<'_, ()> = loading_indicator(&Theme::dark(), "Loading notes", None);
    }

    #[test]
    fn progress_is_clamped() {
        let _: iced::Element<'_, ()> = loading_indicator(&Theme::light(), "Loading", Some(4.0));
    }
}
