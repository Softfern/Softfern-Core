//! A live theme and design-token playground.
//!
//! The example responds to operating-system theme changes and shows the
//! palette, typography, spacing, shape, motion, and accessibility tokens.

use std::fmt;

use iced::widget::{column, container, row, scrollable, space, text, Column, Row};
use iced::{Alignment, Color, Element, Length, Task};
use softfern_ui::components::text as ui_text;
use softfern_ui::theme::{
    system_theme, system_theme_changes, Accessibility, MotionToken, RadiusToken, Space,
    Space as SpacingToken, TextRole, Theme, ThemeMode, ThemePreference,
};
use softfern_ui::{
    button, dropdown, page, setting_row, settings_section, switch, text_input, toolbar,
    ButtonVariant, Icon,
};

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .theme(App::iced_theme)
        .subscription(App::subscription)
        .window_size((1240.0, 860.0))
        .centered()
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum AccentChoice {
    #[default]
    Fern,
    Ocean,
    Amber,
    Rose,
}

impl fmt::Display for AccentChoice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Fern => "Fern green",
            Self::Ocean => "Ocean blue",
            Self::Amber => "Amber",
            Self::Rose => "Rose",
        })
    }
}

impl AccentChoice {
    fn apply(self, theme: Theme) -> Theme {
        match self {
            Self::Fern => theme,
            Self::Ocean => theme.with_accent(Color::from_rgb(0.10, 0.38, 0.62)),
            Self::Amber => theme.with_accent(Color::from_rgb(0.68, 0.43, 0.08)),
            Self::Rose => theme.with_accent(Color::from_rgb(0.64, 0.25, 0.34)),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    SystemTheme(ThemeMode),
    PreferenceChanged(ThemePreference),
    AccentChanged(AccentChoice),
    ScaleChanged(f32),
    ReducedMotion(bool),
    HighContrast(bool),
    LargeText(bool),
    NameChanged(String),
    Reset,
}

struct App {
    preference: ThemePreference,
    system_mode: ThemeMode,
    accent: AccentChoice,
    scale: f32,
    reduced_motion: bool,
    high_contrast: bool,
    large_text: bool,
    name: String,
}

// Iced callbacks receive `&self` even when an application does not read it.
#[allow(clippy::unused_self)]
impl App {
    fn new() -> (Self, Task<Message>) {
        (
            Self {
                preference: ThemePreference::System,
                system_mode: ThemeMode::Light,
                accent: AccentChoice::Fern,
                scale: 1.0,
                reduced_motion: false,
                high_contrast: false,
                large_text: false,
                name: "Fern".into(),
            },
            system_theme().map(Message::SystemTheme),
        )
    }

    fn theme(&self) -> Theme {
        let accessibility = Accessibility {
            reduced_motion: self.reduced_motion,
            text_scale: if self.large_text { 1.25 } else { 1.0 },
            high_contrast: self.high_contrast,
            focus_visible: true,
        };

        let theme = Theme::resolve(self.preference, self.system_mode)
            .with_interface_scale(self.scale)
            .with_accessibility(accessibility);

        self.accent.apply(theme)
    }

    fn iced_theme(&self) -> iced::Theme {
        self.theme().iced_theme()
    }

    fn title(&self) -> String {
        "Theme playground - Softfern Core".into()
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        system_theme_changes().map(Message::SystemTheme)
    }

    #[allow(clippy::needless_pass_by_value)] // Iced message callbacks own their message.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SystemTheme(mode) => self.system_mode = mode,
            Message::PreferenceChanged(preference) => self.preference = preference,
            Message::AccentChanged(accent) => self.accent = accent,
            Message::ScaleChanged(scale) => self.scale = scale,
            Message::ReducedMotion(reduced) => self.reduced_motion = reduced,
            Message::HighContrast(contrast) => self.high_contrast = contrast,
            Message::LargeText(large) => self.large_text = large,
            Message::NameChanged(name) => self.name = name,
            Message::Reset => {
                self.preference = ThemePreference::System;
                self.accent = AccentChoice::Fern;
                self.scale = 1.0;
                self.reduced_motion = false;
                self.high_contrast = false;
                self.large_text = false;
            }
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let theme = self.theme();
        let palette = theme.ui_palette();

        let mark = container(Icon::view::<Message>(
            Icon::Palette,
            22.0 * theme.scale,
            palette.accent,
        ))
        .width(Length::Fixed(42.0 * theme.scale))
        .height(Length::Fixed(42.0 * theme.scale))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.accent_subtle)),
            border: iced::Border {
                color: palette.accent,
                width: 1.0,
                radius: 12.0.into(),
            },
            ..iced::widget::container::Style::default()
        });

        let effective = theme.mode;
        let mode_badge = container(
            text(format!("{effective} theme"))
                .size(theme.font_size(TextRole::Caption))
                .font(theme.font(TextRole::Caption))
                .color(palette.accent),
        )
        .padding([theme.space(Space::Xs) / 2.0, theme.space(Space::Sm)])
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.accent_subtle)),
            border: iced::Border {
                color: palette.accent,
                width: 1.0,
                radius: 999.0.into(),
            },
            ..iced::widget::container::Style::default()
        });

        let bar = toolbar(
            &theme,
            row![
                mark,
                column![
                    text("Theme playground")
                        .size(theme.font_size(TextRole::Title))
                        .font(theme.font(TextRole::Title))
                        .color(palette.text),
                    text("Design tokens update live across every component.")
                        .size(theme.font_size(TextRole::Caption))
                        .color(palette.text_muted),
                ]
                .spacing(2.0),
                space::horizontal(),
                mode_badge,
                button(&theme, "Reset")
                    .variant(ButtonVariant::Ghost)
                    .icon(Icon::History)
                    .on_press(Message::Reset),
            ]
            .spacing(theme.space(Space::Md))
            .align_y(Alignment::Center),
        );

        let controls = self.controls(&theme);
        let preview = self.preview(&theme);

        page(
            &theme,
            column![
                bar,
                row![
                    container(controls)
                        .width(Length::Fixed(320.0 * theme.scale))
                        .padding(theme.space(Space::Lg))
                        .style({
                            let card_theme = theme.clone();
                            move |_iced_theme| softfern_ui::styles::card(&card_theme)
                        }),
                    container(scrollable(preview).height(Length::Fill))
                        .width(Length::Fill)
                        .height(Length::Fill),
                ]
                .spacing(theme.space(Space::Lg))
                .padding(iced::Padding::from([
                    theme.space(Space::Lg),
                    theme.space(Space::Lg),
                ]))
                .height(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .into()
    }

    fn controls(&self, theme: &Theme) -> Element<'_, Message> {
        let palette = theme.ui_palette();

        let preference = column![
            mini_label(theme, "Theme preference"),
            dropdown(
                theme,
                vec![
                    ThemePreference::System,
                    ThemePreference::Light,
                    ThemePreference::Dark,
                ],
                Some(self.preference),
                Message::PreferenceChanged,
            )
            .width(Length::Fill),
        ]
        .spacing(theme.space(Space::Xs));

        let accent = column![
            mini_label(theme, "Accent"),
            dropdown(
                theme,
                vec![
                    AccentChoice::Fern,
                    AccentChoice::Ocean,
                    AccentChoice::Amber,
                    AccentChoice::Rose,
                ],
                Some(self.accent),
                Message::AccentChanged,
            )
            .width(Length::Fill),
        ]
        .spacing(theme.space(Space::Xs));

        let scale = column![
            mini_label(theme, "Interface scale"),
            row![
                scale_button(theme, self.scale, 1.0, "100%"),
                scale_button(theme, self.scale, 1.15, "115%"),
                scale_button(theme, self.scale, 1.3, "130%"),
            ]
            .spacing(theme.space(Space::Xs)),
        ]
        .spacing(theme.space(Space::Xs));

        let accessibility = column![
            switch(theme, self.reduced_motion, "Reduce motion").on_toggle(Message::ReducedMotion),
            switch(theme, self.high_contrast, "High contrast").on_toggle(Message::HighContrast),
            switch(theme, self.large_text, "Larger text (125%)").on_toggle(Message::LargeText),
        ]
        .spacing(theme.space(Space::Md));

        let system = column![
            mini_label(theme, "System mode"),
            text(self.system_mode.to_string())
                .size(theme.font_size(TextRole::Body))
                .color(palette.text_secondary),
            text(format!("Preference: {}", self.preference))
                .size(theme.font_size(TextRole::Caption))
                .color(palette.text_muted),
        ]
        .spacing(theme.space(Space::Xs));

        column![preference, accent, scale, accessibility, system,]
            .spacing(theme.space(Space::Lg))
            .width(Length::Fill)
            .into()
    }

    fn preview(&self, theme: &Theme) -> Element<'_, Message> {
        let palette = theme.ui_palette();
        let mut sections: Vec<Element<'_, Message>> = Vec::new();

        sections.push(settings_section(
            theme,
            "Color",
            "Semantic colors adapt to light, dark, accent, and contrast settings.",
            color_swatches(theme),
        ));

        let typography = column![
            ui_text::styled(theme, "Display 32", TextRole::Display),
            ui_text::styled(theme, "Heading 24", TextRole::Heading),
            ui_text::styled(theme, "Title 20", TextRole::Title),
            ui_text::styled(
                theme,
                "Body 14 - The quick fern unfurls in the shade.",
                TextRole::Body
            ),
            ui_text::styled(theme, "Label 13", TextRole::Label),
            ui_text::styled(theme, "Caption 12 - Supporting metadata", TextRole::Caption),
            ui_text::mono(theme, "monospace: crates/softfern-ui"),
        ]
        .spacing(theme.space(Space::Sm));

        sections.push(settings_section(
            theme,
            "Typography",
            "Named text roles select the platform font and the intended weight.",
            typography,
        ));

        sections.push(settings_section(
            theme,
            "Spacing and shape",
            "Spacing and radii scale with the interface scale.",
            spacing_and_radii(theme),
        ));

        let motion = column![
            text(format!(
                "Fast {} ms | Normal {} ms | Slow {} ms",
                theme.animation(MotionToken::Fast).as_millis(),
                theme.animation(MotionToken::Normal).as_millis(),
                theme.animation(MotionToken::Slow).as_millis(),
            ))
            .size(theme.font_size(TextRole::Body))
            .color(palette.text_secondary),
            text(format!(
                "Reduced motion: {} | High contrast: {} | Text scale: {:.0}%",
                self.reduced_motion,
                self.high_contrast,
                theme.accessibility.text_scale * 100.0,
            ))
            .size(theme.font_size(TextRole::Caption))
            .color(palette.text_muted),
        ]
        .spacing(theme.space(Space::Xs));

        sections.push(settings_section(
            theme,
            "Motion and accessibility",
            "Accessibility preferences are applied by the token helpers.",
            motion,
        ));

        let sample_controls = column![
            setting_row(
                theme,
                "Text input",
                "Inputs, text, focus colors, and borders all use the same theme.",
                text_input(theme, "Your name", &self.name)
                    .on_input(Message::NameChanged)
                    .width(Length::Fixed(240.0 * theme.scale)),
            ),
            row![
                button(theme, "Primary")
                    .variant(ButtonVariant::Primary)
                    .icon(Icon::CheckCircle),
                button(theme, "Secondary"),
                button(theme, "Ghost").variant(ButtonVariant::Ghost),
                button(theme, "Danger").variant(ButtonVariant::Danger),
            ]
            .spacing(theme.space(Space::Sm)),
        ]
        .spacing(theme.space(Space::Lg));

        sections.push(settings_section(
            theme,
            "Live components",
            "A small sample of controls rendered with the current tokens.",
            sample_controls,
        ));

        column(sections)
            .spacing(theme.space(Space::Xl))
            .padding(iced::Padding::from([
                theme.space(Space::Xs),
                theme.space(Space::Xs),
            ]))
            .width(Length::Fill)
            .into()
    }
}

fn scale_button<'a>(
    theme: &Theme,
    current: f32,
    value: f32,
    label: &'a str,
) -> Element<'a, Message> {
    let selected = (current - value).abs() < f32::EPSILON;

    button(theme, label)
        .variant(if selected {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .size(softfern_ui::theme::ControlSize::Small)
        .on_press(Message::ScaleChanged(value))
        .into()
}

fn mini_label<'a>(theme: &Theme, label: &'a str) -> Element<'a, Message> {
    text(label)
        .size(theme.font_size(TextRole::Caption))
        .font(theme.font(TextRole::Caption))
        .color(theme.ui_palette().text_muted)
        .into()
}

fn color_swatches(theme: &Theme) -> Element<'static, Message> {
    let palette = theme.ui_palette();
    let colors = [
        ("Background", palette.background),
        ("Surface", palette.surface),
        ("Elevated", palette.surface_elevated),
        ("Accent", palette.accent),
        ("Success", palette.success),
        ("Warning", palette.warning),
        ("Danger", palette.danger),
        ("Info", palette.info),
        ("Text", palette.text),
    ];

    let mut rows = Column::new()
        .spacing(theme.space(Space::Sm))
        .width(Length::Fill);

    for chunk in colors.chunks(3) {
        let mut current = Row::new()
            .spacing(theme.space(Space::Sm))
            .width(Length::Fill);
        for (label, color) in chunk {
            current = current.push(swatch(theme, label, *color));
        }
        rows = rows.push(current);
    }

    rows.into()
}

fn swatch(theme: &Theme, label: &str, color: Color) -> Element<'static, Message> {
    let palette = theme.ui_palette();
    let block = container(text("").size(1.0))
        .width(Length::Fill)
        .height(Length::Fixed(48.0 * theme.scale))
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(color)),
            border: iced::Border {
                color: palette.border_strong,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..iced::widget::container::Style::default()
        });

    column![
        block,
        text(label.to_owned())
            .size(theme.font_size(TextRole::Caption))
            .font(theme.font(TextRole::Caption))
            .color(palette.text),
        text(color_hex(color))
            .size(theme.font_size(TextRole::Caption))
            .font(theme.typography.monospace)
            .color(palette.text_muted),
    ]
    .spacing(theme.space(Space::Xs))
    .width(Length::Fill)
    .into()
}

fn spacing_and_radii(theme: &Theme) -> Element<'static, Message> {
    let palette = theme.ui_palette();
    let spacing = [
        ("XS", SpacingToken::Xs),
        ("SM", SpacingToken::Sm),
        ("MD", SpacingToken::Md),
        ("LG", SpacingToken::Lg),
        ("XL", SpacingToken::Xl),
        ("XXL", SpacingToken::Xxl),
    ];

    let mut spacing_row = Row::new()
        .spacing(theme.space(Space::Sm))
        .align_y(Alignment::End);
    for (label, token) in spacing {
        let value = theme.space(token);
        spacing_row = spacing_row.push(
            column![
                container(text("").size(1.0))
                    .width(Length::Fixed(32.0 * theme.scale))
                    .height(Length::Fixed(value))
                    .style(move |_iced_theme| iced::widget::container::Style {
                        background: Some(iced::Background::Color(palette.accent)),
                        border: iced::Border {
                            radius: 4.0.into(),
                            ..iced::Border::default()
                        },
                        ..iced::widget::container::Style::default()
                    }),
                text(format!("{label} {value:.0}"))
                    .size(theme.font_size(TextRole::Caption))
                    .color(palette.text_muted),
            ]
            .spacing(theme.space(Space::Xs))
            .align_x(Alignment::Center),
        );
    }

    let radii = [
        ("SM", RadiusToken::Sm),
        ("MD", RadiusToken::Md),
        ("LG", RadiusToken::Lg),
        ("XL", RadiusToken::Xl),
        ("Pill", RadiusToken::Pill),
    ];
    let mut radius_row = Row::new()
        .spacing(theme.space(Space::Md))
        .align_y(Alignment::Center);
    for (label, token) in radii {
        let radius = theme.radius(token).min(28.0 * theme.scale);
        radius_row = radius_row.push(
            column![
                container(text("").size(1.0))
                    .width(Length::Fixed(48.0 * theme.scale))
                    .height(Length::Fixed(48.0 * theme.scale))
                    .style(move |_iced_theme| iced::widget::container::Style {
                        background: Some(iced::Background::Color(palette.accent_subtle)),
                        border: iced::Border {
                            color: palette.accent,
                            width: 1.0,
                            radius: radius.into(),
                        },
                        ..iced::widget::container::Style::default()
                    }),
                text(format!("{label} {:.0}", theme.radius(token)))
                    .size(theme.font_size(TextRole::Caption))
                    .color(palette.text_muted),
            ]
            .spacing(theme.space(Space::Xs))
            .align_x(Alignment::Center),
        );
    }

    column![spacing_row, radius_row]
        .spacing(theme.space(Space::Lg))
        .into()
}

fn color_hex(color: Color) -> String {
    let red = (color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let green = (color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let blue = (color.b.clamp(0.0, 1.0) * 255.0).round() as u8;

    if color.a < 1.0 {
        format!("#{red:02X}{green:02X}{blue:02X} alpha {:.2}", color.a)
    } else {
        format!("#{red:02X}{green:02X}{blue:02X}")
    }
}
