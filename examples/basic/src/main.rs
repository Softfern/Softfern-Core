//! A minimal interactive application built with `softfern-core` and `softfern-ui`.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length, Task};
use softfern_core::{about_info, ui::theme::ThemePreference, AppMetadata};
use softfern_ui::theme::{system_theme, system_theme_changes, Theme, ThemeMode};
use softfern_ui::{button, page, ButtonVariant, Icon};

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .theme(App::iced_theme)
        .subscription(App::subscription)
        .window_size((820.0, 620.0))
        .centered()
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    SystemTheme(ThemeMode),
    ToggleTheme,
    Increment,
    Reset,
    OpenAbout,
    CloseAbout,
}

struct App {
    metadata: AppMetadata,
    preference: ThemePreference,
    system_mode: ThemeMode,
    count: u32,
    about_open: bool,
}

// Iced callbacks receive `&self` even when an application does not read it.
#[allow(clippy::unused_self)]
impl App {
    fn new() -> (Self, Task<Message>) {
        let metadata = AppMetadata::new(
            "Example Notes",
            env!("CARGO_PKG_VERSION"),
            "dev.example.notes",
            "Example Works",
        )
        .with_description(
            "A small, local-first notes demo built with a reusable desktop foundation.",
        )
        .with_repository("https://example.dev/notes")
        .with_license("MIT")
        .with_copyright("Copyright 2026 Example Works");

        (
            Self {
                metadata,
                preference: ThemePreference::System,
                system_mode: ThemeMode::Light,
                count: 0,
                about_open: false,
            },
            system_theme().map(Message::SystemTheme),
        )
    }

    fn theme_mode(&self) -> ThemeMode {
        self.preference.resolve(self.system_mode)
    }

    fn theme(&self) -> Theme {
        Theme::for_mode(self.theme_mode())
    }

    fn iced_theme(&self) -> iced::Theme {
        self.theme().iced_theme()
    }

    fn title(&self) -> String {
        format!("{} - Softfern Core example", self.metadata.name)
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        system_theme_changes().map(Message::SystemTheme)
    }

    #[allow(clippy::needless_pass_by_value)] // Iced message callbacks own their message.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SystemTheme(mode) => self.system_mode = mode,
            Message::ToggleTheme => {
                self.preference = match self.theme_mode() {
                    ThemeMode::Light => ThemePreference::Dark,
                    ThemeMode::Dark => ThemePreference::Light,
                };
            }
            Message::Increment => self.count += 1,
            Message::Reset => self.count = 0,
            Message::OpenAbout => self.about_open = true,
            Message::CloseAbout => self.about_open = false,
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let theme = self.theme();
        let palette = theme.ui_palette();

        let mark = container(Icon::view::<Message>(
            Icon::Leaf,
            28.0 * theme.scale,
            palette.accent,
        ))
        .width(Length::Fixed(56.0 * theme.scale))
        .height(Length::Fixed(56.0 * theme.scale))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.accent_subtle)),
            border: iced::Border {
                color: palette.accent,
                width: 1.0,
                radius: 16.0.into(),
            },
            ..iced::widget::container::Style::default()
        });

        let counter = row![
            text(format!("{}", self.count))
                .size(theme.font_size(softfern_ui::theme::TextRole::Display))
                .font(theme.font(softfern_ui::theme::TextRole::Display))
                .color(palette.text),
            text("clicks")
                .size(theme.font_size(softfern_ui::theme::TextRole::Body))
                .color(palette.text_secondary),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Sm))
        .align_y(Alignment::End);

        let content = column![
            mark,
            text(self.metadata.name.clone())
                .size(theme.font_size(softfern_ui::theme::TextRole::Heading))
                .font(theme.font(softfern_ui::theme::TextRole::Heading))
                .color(palette.text),
            text(self.metadata.description.clone())
                .size(theme.font_size(softfern_ui::theme::TextRole::Body))
                .color(palette.text_secondary),
            counter,
            row![
                button(&theme, "Count")
                    .variant(ButtonVariant::Primary)
                    .icon(Icon::Add)
                    .on_press(Message::Increment),
                button(&theme, "Reset")
                    .variant(ButtonVariant::Secondary)
                    .on_press_maybe((self.count > 0).then_some(Message::Reset)),
                button(&theme, "About")
                    .variant(ButtonVariant::Ghost)
                    .on_press(Message::OpenAbout),
            ]
            .spacing(theme.space(softfern_ui::theme::Space::Sm)),
            button(
                &theme,
                match self.theme_mode() {
                    ThemeMode::Light => "Switch to dark theme",
                    ThemeMode::Dark => "Switch to light theme",
                },
            )
            .variant(ButtonVariant::Secondary)
            .icon(match self.theme_mode() {
                ThemeMode::Light => Icon::Moon,
                ThemeMode::Dark => Icon::Sun,
            })
            .on_press(Message::ToggleTheme),
            text(format!("Softfern Core {}", softfern_core::VERSION))
                .size(theme.font_size(softfern_ui::theme::TextRole::Caption))
                .color(palette.text_muted),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Md))
        .width(Length::Fill)
        .align_x(Alignment::Center);

        let card_theme = theme.clone();
        let card = container(content)
            .width(Length::Fill)
            .max_width(520.0 * theme.scale)
            .padding(theme.space(softfern_ui::theme::Space::Xl))
            .style(move |_iced_theme| softfern_ui::styles::card(&card_theme));

        let base = page(
            &theme,
            container(card)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .padding(theme.space(softfern_ui::theme::Space::Section)),
        );

        if self.about_open {
            let info = about_info(&self.metadata);
            let panel = softfern_ui::dialog(
                &theme,
                format!("About {}", self.metadata.name),
                softfern_ui::about_page(&theme, &info),
                Some(Message::CloseAbout),
            );
            softfern_ui::modal(&theme, base, panel)
        } else {
            base.into()
        }
    }
}
