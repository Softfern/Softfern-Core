//! A persistent settings example backed by `softfern-config`.
//!
//! Preferences are stored in the platform configuration directory in TOML.
//! The example is intentionally local-only.

use std::fmt;

use iced::widget::{column, row, text};
use iced::{Element, Length, Task};
use serde::{Deserialize, Serialize};
use softfern_core::config::{
    ConfigFormat, ConfigManager, ConfigSchema, ConfigSource, ConfigValidationError, ProjectPaths,
};
use softfern_ui::theme::{
    system_theme, system_theme_changes, Accessibility, Space, TextRole, Theme, ThemeMode,
    ThemePreference,
};
use softfern_ui::{
    button, divider, dropdown, notification, setting_row, settings_page, settings_section, switch,
    ButtonVariant, Icon, NotificationKind,
};

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .theme(App::iced_theme)
        .subscription(App::subscription)
        .window_size((1040.0, 820.0))
        .centered()
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ThemeSetting {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeSetting {
    fn preference(self) -> ThemePreference {
        match self {
            Self::System => ThemePreference::System,
            Self::Light => ThemePreference::Light,
            Self::Dark => ThemePreference::Dark,
        }
    }
}

impl fmt::Display for ThemeSetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::System => "Follow system",
            Self::Light => "Light",
            Self::Dark => "Dark",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum AccentChoice {
    #[default]
    Fern,
    Ocean,
    Amber,
    Rose,
}

impl AccentChoice {
    fn apply(self, theme: Theme) -> Theme {
        match self {
            Self::Fern => theme,
            Self::Ocean => theme.with_accent(iced::Color::from_rgb(0.10, 0.38, 0.62)),
            Self::Amber => theme.with_accent(iced::Color::from_rgb(0.68, 0.43, 0.08)),
            Self::Rose => theme.with_accent(iced::Color::from_rgb(0.64, 0.25, 0.34)),
        }
    }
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    theme: ThemeSetting,
    accent: AccentChoice,
    interface_scale: f32,
    reduced_motion: bool,
    save_notifications: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeSetting::System,
            accent: AccentChoice::Fern,
            interface_scale: 1.0,
            reduced_motion: false,
            save_notifications: true,
        }
    }
}

impl ConfigSchema for Settings {
    const CURRENT_VERSION: u64 = 1;

    fn validate(&self) -> Result<(), ConfigValidationError> {
        if !(0.8..=1.6).contains(&self.interface_scale) {
            return Err(ConfigValidationError::new(
                "interface scale must be between 0.8 and 1.6",
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
struct Status {
    kind: NotificationKind,
    title: String,
    message: String,
}

#[derive(Debug, Clone)]
enum Message {
    SystemTheme(ThemeMode),
    ThemeChanged(ThemeSetting),
    AccentChanged(AccentChoice),
    ScaleChanged(f32),
    ReducedMotionChanged(bool),
    SaveNotificationsChanged(bool),
    Reload,
    ResetDefaults,
    DismissStatus,
}

struct App {
    manager: Option<ConfigManager<Settings>>,
    config_path: String,
    source: Option<ConfigSource>,
    settings: Settings,
    system_mode: ThemeMode,
    status: Option<Status>,
}

// Iced callbacks receive `&self` even when an application does not read it.
#[allow(clippy::unused_self)]
impl App {
    fn new() -> (Self, Task<Message>) {
        let defaults = Settings::default();
        let paths = ProjectPaths::new("dev.example", "Example Works", "Example Settings");
        let manager = match paths {
            Some(paths) => {
                ConfigManager::for_project(&paths, "settings.toml", ConfigFormat::Toml, defaults)
            }
            None => ConfigManager::new(
                "softfern-settings-example.toml",
                ConfigFormat::Toml,
                defaults,
            ),
        };
        let config_path = manager.path().display().to_string();

        let mut app = Self {
            manager: Some(manager),
            config_path,
            source: None,
            settings: Settings::default(),
            system_mode: ThemeMode::Light,
            status: None,
        };
        app.load_config(false);

        (app, system_theme().map(Message::SystemTheme))
    }

    fn theme_mode(&self) -> ThemeMode {
        self.settings.theme.preference().resolve(self.system_mode)
    }

    fn theme(&self) -> Theme {
        let theme = Theme::for_mode(self.theme_mode())
            .with_interface_scale(self.settings.interface_scale)
            .with_accessibility(Accessibility {
                reduced_motion: self.settings.reduced_motion,
                ..Accessibility::default()
            });

        self.settings.accent.apply(theme)
    }

    fn iced_theme(&self) -> iced::Theme {
        self.theme().iced_theme()
    }

    fn title(&self) -> String {
        "Example Settings - Softfern Core".into()
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        system_theme_changes().map(Message::SystemTheme)
    }

    #[allow(clippy::needless_pass_by_value)] // Iced message callbacks own their message.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SystemTheme(mode) => self.system_mode = mode,
            Message::ThemeChanged(theme) => {
                self.settings.theme = theme;
                self.persist();
            }
            Message::AccentChanged(accent) => {
                self.settings.accent = accent;
                self.persist();
            }
            Message::ScaleChanged(scale) => {
                self.settings.interface_scale = scale;
                self.persist();
            }
            Message::ReducedMotionChanged(reduced) => {
                self.settings.reduced_motion = reduced;
                self.persist();
            }
            Message::SaveNotificationsChanged(save) => {
                self.settings.save_notifications = save;
                self.persist();
            }
            Message::Reload => self.load_config(true),
            Message::ResetDefaults => self.reset_config(),
            Message::DismissStatus => self.status = None,
        }

        Task::none()
    }

    fn persist(&mut self) {
        let Some(manager) = &self.manager else {
            self.status = Some(Status {
                kind: NotificationKind::Danger,
                title: "Settings are not persisted".into(),
                message: "No platform configuration directory is available.".into(),
            });
            return;
        };

        match manager.save(&self.settings) {
            Ok(()) if self.settings.save_notifications => {
                self.status = Some(Status {
                    kind: NotificationKind::Success,
                    title: "Settings saved".into(),
                    message: "Changes were written atomically to disk.".into(),
                });
            }
            Ok(()) => self.status = None,
            Err(error) => {
                self.status = Some(Status {
                    kind: NotificationKind::Danger,
                    title: "Could not save settings".into(),
                    message: error.to_string(),
                });
            }
        }
    }

    fn load_config(&mut self, show_status: bool) {
        let Some(manager) = &self.manager else {
            return;
        };

        match manager.load() {
            Ok(loaded) => {
                self.settings = loaded.config;
                self.source = Some(loaded.source);
                if show_status {
                    let (kind, title, message) = if let Some(error) = loaded.recovered_error {
                        (
                            NotificationKind::Warning,
                            "Recovered from a damaged file",
                            format!("{error}. The previous file was preserved as a backup."),
                        )
                    } else {
                        (
                            NotificationKind::Info,
                            "Settings loaded",
                            format!("Source: {:?}.", loaded.source),
                        )
                    };
                    self.status = Some(Status {
                        kind,
                        title: title.into(),
                        message,
                    });
                }
            }
            Err(error) => {
                self.status = Some(Status {
                    kind: NotificationKind::Danger,
                    title: "Could not load settings".into(),
                    message: error.to_string(),
                });
            }
        }
    }

    fn reset_config(&mut self) {
        let Some(manager) = &self.manager else {
            return;
        };

        match manager.reset() {
            Ok(()) => {
                self.settings = manager.defaults().clone();
                self.source = Some(ConfigSource::Created);
                self.status = Some(Status {
                    kind: NotificationKind::Success,
                    title: "Defaults restored".into(),
                    message: "The configuration file was replaced with defaults.".into(),
                });
            }
            Err(error) => {
                self.status = Some(Status {
                    kind: NotificationKind::Danger,
                    title: "Could not reset settings".into(),
                    message: error.to_string(),
                });
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let theme = self.theme();
        let palette = theme.ui_palette();

        let mut content: Vec<Element<'_, Message>> = Vec::new();

        if let Some(status) = &self.status {
            content.push(
                notification(
                    &theme,
                    status.kind,
                    status.title.clone(),
                    status.message.clone(),
                    Some(Message::DismissStatus),
                )
                .into(),
            );
        }

        let appearance = column![
            setting_row(
                &theme,
                "Theme",
                "Choose a light, dark, or system-following interface.",
                dropdown(
                    &theme,
                    vec![
                        ThemeSetting::System,
                        ThemeSetting::Light,
                        ThemeSetting::Dark
                    ],
                    Some(self.settings.theme),
                    Message::ThemeChanged,
                )
                .width(Length::Fixed(200.0 * theme.scale)),
            ),
            divider(&theme),
            setting_row(
                &theme,
                "Accent",
                "Brand the interface without changing component structure.",
                dropdown(
                    &theme,
                    vec![
                        AccentChoice::Fern,
                        AccentChoice::Ocean,
                        AccentChoice::Amber,
                        AccentChoice::Rose,
                    ],
                    Some(self.settings.accent),
                    Message::AccentChanged,
                )
                .width(Length::Fixed(200.0 * theme.scale)),
            ),
            divider(&theme),
            setting_row(
                &theme,
                "Interface scale",
                "Scale spacing, controls, radii, and text together.",
                row![
                    scale_button(&theme, self.settings.interface_scale, 1.0, "100%"),
                    scale_button(&theme, self.settings.interface_scale, 1.15, "115%"),
                    scale_button(&theme, self.settings.interface_scale, 1.3, "130%"),
                ]
                .spacing(theme.space(Space::Xs)),
            ),
        ]
        .spacing(theme.space(Space::Lg));

        content.push(settings_section(
            &theme,
            "Appearance",
            "Visual preferences update immediately and are saved to disk.",
            appearance,
        ));

        let behavior = column![
            switch(&theme, self.settings.reduced_motion, "Reduce motion",)
                .on_toggle(Message::ReducedMotionChanged),
            switch(
                &theme,
                self.settings.save_notifications,
                "Show confirmation after saving",
            )
            .on_toggle(Message::SaveNotificationsChanged),
        ]
        .spacing(theme.space(Space::Lg));

        content.push(settings_section(
            &theme,
            "Behavior",
            "Accessibility and feedback preferences.",
            behavior,
        ));

        let source = self
            .source
            .map_or_else(|| "not loaded".to_owned(), |source| format!("{source:?}"));
        let config_details = column![
            widget_label(&theme, "Configuration file"),
            text(self.config_path.clone())
                .size(theme.font_size(TextRole::Body))
                .font(theme.typography.monospace)
                .color(palette.text_secondary)
                .width(Length::Fill),
            widget_label(&theme, "Last load"),
            text(format!("Source: {source}"))
                .size(theme.font_size(TextRole::Body))
                .color(palette.text_secondary),
            row![
                button(&theme, "Reload from disk")
                    .variant(ButtonVariant::Secondary)
                    .icon(Icon::History)
                    .on_press(Message::Reload),
                button(&theme, "Reset to defaults")
                    .variant(ButtonVariant::Ghost)
                    .on_press(Message::ResetDefaults),
            ]
            .spacing(theme.space(Space::Sm)),
        ]
        .spacing(theme.space(Space::Sm))
        .width(Length::Fill);

        content.push(settings_section(
            &theme,
            "Configuration",
            "TOML storage uses platform directories, validation, migrations, atomic writes, and corruption recovery.",
            config_details,
        ));

        content.push(settings_section(
            &theme,
            "Privacy",
            "Local only by design.",
            text(
                "This example makes no network requests and contains no telemetry, analytics, accounts, or advertising.",
            )
            .size(theme.font_size(TextRole::Body))
            .color(palette.text_secondary)
            .width(Length::Fill),
        ));

        settings_page(
            &theme,
            "Settings",
            "Customize the interface. Preferences are validated and saved locally.",
            column(content)
                .spacing(theme.space(Space::Xl))
                .width(Length::Fill),
        )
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
        .on_press(Message::ScaleChanged(value))
        .into()
}

fn widget_label<'a>(theme: &Theme, label: &'a str) -> Element<'a, Message> {
    text(label)
        .size(theme.font_size(TextRole::Caption))
        .font(theme.font(TextRole::Caption))
        .color(theme.ui_palette().text_muted)
        .width(Length::Fill)
        .into()
}
