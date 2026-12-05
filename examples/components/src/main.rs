//! A component gallery for the reusable Softfern UI library.

use iced::widget::{self, column, container, mouse_area, row, scrollable, space};
use iced::{Alignment, Element, Length, Point, Task};
use softfern_core::{about_info, AppMetadata};
use softfern_ui::context_menu::{context_menu, context_menu_layer, ContextMenuItem};
use softfern_ui::theme::{system_theme, system_theme_changes, Theme, ThemeMode, ThemePreference};
use softfern_ui::{
    button, checkbox, dialog, divider, dropdown, empty_state, error_message, icon_button,
    loading_indicator, modal, notification, page, search_bar, setting_row, settings_section,
    sidebar, switch, text_input, toolbar, ButtonVariant, Icon, NotificationKind,
};

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .theme(App::iced_theme)
        .subscription(App::subscription)
        .window_size((1180.0, 820.0))
        .centered()
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Components,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Density {
    Compact,
    Comfortable,
    Spacious,
}

impl std::fmt::Display for Density {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Compact => "Compact",
            Self::Comfortable => "Comfortable",
            Self::Spacious => "Spacious",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NoticeKind {
    Info,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone)]
enum Message {
    SystemTheme(ThemeMode),
    ToggleTheme,
    PageSelected(Page),
    NameChanged(String),
    SearchChanged(String),
    ClearSearch,
    CheckboxToggled(bool),
    SwitchToggled(bool),
    DensitySelected(Density),
    ShowNotice(NoticeKind),
    DismissNotification,
    OpenDialog,
    CloseDialog,
    ConfirmDialog,
    OpenContextMenu,
    CloseContextMenu,
    CursorMoved(Point),
    MenuCopy,
    MenuDuplicate,
    MenuDelete,
    Retry,
}

struct App {
    metadata: AppMetadata,
    preference: ThemePreference,
    system_mode: ThemeMode,
    page: Page,
    name: String,
    search: String,
    checked: bool,
    toggled: bool,
    density: Option<Density>,
    notice: Option<NoticeKind>,
    dialog_open: bool,
    context_open: bool,
    cursor: Point,
}

// Iced callbacks receive `&self` even when an application does not read it.
#[allow(clippy::unused_self)]
impl App {
    fn new() -> (Self, Task<Message>) {
        let metadata = AppMetadata::new(
            "Example Studio",
            env!("CARGO_PKG_VERSION"),
            "dev.example.studio",
            "Example Works",
        )
        .with_description(
            "A component gallery demonstrating the reusable Softfern Core foundation.",
        )
        .with_repository("https://example.dev/studio")
        .with_license("MIT")
        .with_copyright("Copyright 2026 Example Works");

        (
            Self {
                metadata,
                preference: ThemePreference::System,
                system_mode: ThemeMode::Light,
                page: Page::Components,
                name: "Fern".into(),
                search: String::new(),
                checked: true,
                toggled: false,
                density: Some(Density::Comfortable),
                notice: None,
                dialog_open: false,
                context_open: false,
                cursor: Point::new(420.0, 300.0),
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
        format!("{} - Components", self.metadata.name)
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
            Message::PageSelected(page) => {
                self.page = page;
                self.context_open = false;
            }
            Message::NameChanged(name) => self.name = name,
            Message::SearchChanged(search) => self.search = search,
            Message::ClearSearch => self.search.clear(),
            Message::CheckboxToggled(checked) => self.checked = checked,
            Message::SwitchToggled(toggled) => self.toggled = toggled,
            Message::DensitySelected(density) => self.density = Some(density),
            Message::ShowNotice(kind) => self.notice = Some(kind),
            Message::DismissNotification => self.notice = None,
            Message::OpenDialog => {
                self.context_open = false;
                self.dialog_open = true;
            }
            Message::CloseDialog => self.dialog_open = false,
            Message::ConfirmDialog => {
                self.dialog_open = false;
                self.notice = Some(NoticeKind::Success);
            }
            Message::OpenContextMenu => self.context_open = true,
            Message::CloseContextMenu => self.context_open = false,
            Message::CursorMoved(position) => self.cursor = position,
            Message::MenuCopy | Message::MenuDuplicate => {
                self.context_open = false;
                self.notice = Some(NoticeKind::Info);
            }
            Message::MenuDelete => {
                self.context_open = false;
                self.notice = Some(NoticeKind::Warning);
            }
            Message::Retry => self.notice = Some(NoticeKind::Info),
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let theme = self.theme();
        let base = self.base_view(&theme);
        let tracked: Element<'_, Message> = mouse_area(base).on_move(Message::CursorMoved).into();

        if self.dialog_open {
            let body = column![
                widget::text(
                    "This dialog is composed from the library's dialog and modal helpers. \
                     The panel is centered above a dimmed page."
                )
                .size(theme.font_size(softfern_ui::theme::TextRole::Body))
                .color(theme.ui_palette().text_secondary),
                row![
                    button(&theme, "Cancel")
                        .variant(ButtonVariant::Ghost)
                        .on_press(Message::CloseDialog),
                    button(&theme, "Confirm")
                        .variant(ButtonVariant::Primary)
                        .on_press(Message::ConfirmDialog),
                ]
                .spacing(theme.space(softfern_ui::theme::Space::Sm)),
            ]
            .spacing(theme.space(softfern_ui::theme::Space::Lg));

            let panel = dialog(&theme, "Example dialog", body, Some(Message::CloseDialog));

            return modal(&theme, tracked, panel);
        }

        if self.context_open {
            let items = vec![
                ContextMenuItem::new("Copy name", Message::MenuCopy)
                    .icon(Icon::Copy)
                    .shortcut("Ctrl+C"),
                ContextMenuItem::new("Duplicate", Message::MenuDuplicate)
                    .icon(Icon::File)
                    .shortcut("Ctrl+D"),
                ContextMenuItem::new("Delete", Message::MenuDelete)
                    .icon(Icon::Trash)
                    .shortcut("Del")
                    .danger(),
            ];

            return context_menu_layer(
                tracked,
                context_menu(&theme, items),
                self.cursor,
                Message::CloseContextMenu,
            );
        }

        tracked
    }

    fn base_view<'a>(&'a self, theme: &Theme) -> Element<'a, Message> {
        let palette = theme.ui_palette();

        let mark = container(Icon::view::<Message>(
            Icon::Leaf,
            20.0 * theme.scale,
            palette.accent,
        ))
        .width(Length::Fixed(36.0 * theme.scale))
        .height(Length::Fixed(36.0 * theme.scale))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.accent_subtle)),
            border: iced::Border {
                color: palette.accent,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..iced::widget::container::Style::default()
        });

        let brand = row![
            mark,
            column![
                widget::text("Example Studio")
                    .size(theme.font_size(softfern_ui::theme::TextRole::Body))
                    .font(theme.typography.semibold)
                    .color(palette.text),
                widget::text("Component gallery")
                    .size(theme.font_size(softfern_ui::theme::TextRole::Caption))
                    .color(palette.text_muted),
            ]
            .spacing(1.0),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Sm))
        .align_y(Alignment::Center);

        let nav = column![
            button(theme, "Components")
                .variant(if self.page == Page::Components {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .icon(Icon::Home)
                .fill_width()
                .on_press(Message::PageSelected(Page::Components)),
            button(theme, "About")
                .variant(if self.page == Page::About {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .icon(Icon::Info)
                .fill_width()
                .on_press(Message::PageSelected(Page::About)),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Xs))
        .width(Length::Fill);

        let sidebar_content = column![
            brand,
            divider(theme),
            nav,
            space::vertical(),
            widget::text(format!("Softfern Core {}", softfern_core::VERSION))
                .size(theme.font_size(softfern_ui::theme::TextRole::Caption))
                .color(palette.text_muted),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Lg))
        .width(Length::Fill)
        .height(Length::Fill);

        let page_title = match self.page {
            Page::Components => "Components",
            Page::About => "About",
        };

        let bar = toolbar(
            theme,
            row![
                icon_button(theme, Icon::Menu)
                    .tooltip("Navigation")
                    .on_press(Message::PageSelected(Page::Components)),
                widget::text(page_title)
                    .size(theme.font_size(softfern_ui::theme::TextRole::Body))
                    .font(theme.typography.medium)
                    .color(palette.text),
                space::horizontal(),
                icon_button(
                    theme,
                    match self.theme_mode() {
                        ThemeMode::Light => Icon::Moon,
                        ThemeMode::Dark => Icon::Sun,
                    }
                )
                .tooltip(match self.theme_mode() {
                    ThemeMode::Light => "Switch to dark theme",
                    ThemeMode::Dark => "Switch to light theme",
                })
                .on_press(Message::ToggleTheme),
                button(theme, "Open dialog")
                    .variant(ButtonVariant::Primary)
                    .icon(Icon::Add)
                    .on_press(Message::OpenDialog),
            ]
            .spacing(theme.space(softfern_ui::theme::Space::Sm))
            .align_y(Alignment::Center),
        );

        let body = match self.page {
            Page::Components => self.gallery(theme),
            Page::About => softfern_ui::about_page(theme, &about_info(&self.metadata)),
        };

        let main = column![bar, body].width(Length::Fill).height(Length::Fill);

        page(
            theme,
            row![
                sidebar(theme, sidebar_content),
                container(main).width(Length::Fill).height(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .into()
    }

    fn gallery<'a>(&'a self, theme: &Theme) -> Element<'a, Message> {
        let palette = theme.ui_palette();
        let mut sections: Vec<Element<'_, Message>> = Vec::new();

        if let Some(notice) = self.notice {
            let (kind, title, message) = match notice {
                NoticeKind::Info => (
                    NotificationKind::Info,
                    "Heads up",
                    "This is a neutral informational notification.",
                ),
                NoticeKind::Success => (
                    NotificationKind::Success,
                    "Action completed",
                    "The example interaction finished successfully.",
                ),
                NoticeKind::Warning => (
                    NotificationKind::Warning,
                    "Please review",
                    "This action would remove an item in a real application.",
                ),
                NoticeKind::Danger => (
                    NotificationKind::Danger,
                    "Something went wrong",
                    "The library renders a destructive attention state.",
                ),
            };

            sections.push(
                notification(
                    theme,
                    kind,
                    title,
                    message,
                    Some(Message::DismissNotification),
                )
                .into(),
            );
        }

        let buttons = column![
            row![
                button(theme, "Primary")
                    .variant(ButtonVariant::Primary)
                    .icon(Icon::CheckCircle)
                    .on_press(Message::ShowNotice(NoticeKind::Success)),
                button(theme, "Secondary").on_press(Message::ShowNotice(NoticeKind::Info)),
                button(theme, "Ghost")
                    .variant(ButtonVariant::Ghost)
                    .on_press(Message::ShowNotice(NoticeKind::Warning)),
                button(theme, "Danger")
                    .variant(ButtonVariant::Danger)
                    .icon(Icon::Trash)
                    .on_press(Message::ShowNotice(NoticeKind::Danger)),
                button(theme, "Disabled").disabled(),
            ]
            .spacing(theme.space(softfern_ui::theme::Space::Sm)),
            row![
                icon_button(theme, Icon::Settings)
                    .tooltip("Settings")
                    .on_press(Message::ShowNotice(NoticeKind::Info)),
                icon_button(theme, Icon::Copy)
                    .tooltip("Copy")
                    .on_press(Message::ShowNotice(NoticeKind::Info)),
                icon_button(theme, Icon::Trash)
                    .tooltip("Delete")
                    .variant(ButtonVariant::Danger)
                    .on_press(Message::ShowNotice(NoticeKind::Danger)),
                icon_button(theme, Icon::Bookmark)
                    .tooltip("Disabled bookmark")
                    .disabled(),
            ]
            .spacing(theme.space(softfern_ui::theme::Space::Sm)),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Md));

        sections.push(settings_section(
            theme,
            "Buttons",
            "Semantic variants, icon buttons, and disabled states.",
            buttons,
        ));

        let inputs = column![
            setting_row(
                theme,
                "Text input",
                "A standard themed field with focus styling.",
                text_input(theme, "Your name", &self.name)
                    .on_input(Message::NameChanged)
                    .width(Length::Fixed(260.0 * theme.scale)),
            ),
            divider(theme),
            setting_row(
                theme,
                "Search bar",
                "A compact search field with a clear action.",
                search_bar(theme, &self.search)
                    .placeholder("Search components")
                    .on_input(Message::SearchChanged)
                    .on_clear(Message::ClearSearch)
                    .width(Length::Fixed(320.0 * theme.scale)),
            ),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Lg));

        sections.push(settings_section(
            theme,
            "Inputs",
            "Text entry and search controls.",
            inputs,
        ));

        let selections = column![
            checkbox(theme, self.checked, "Enable local autosave")
                .on_toggle(Message::CheckboxToggled),
            switch(theme, self.toggled, "Reduce interface motion")
                .on_toggle(Message::SwitchToggled),
            setting_row(
                theme,
                "Dropdown",
                "Use a pick list for a small set of mutually exclusive options.",
                dropdown(
                    theme,
                    vec![Density::Compact, Density::Comfortable, Density::Spacious],
                    self.density,
                    Message::DensitySelected,
                )
                .width(Length::Fixed(200.0 * theme.scale)),
            ),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Lg));

        sections.push(settings_section(
            theme,
            "Selection controls",
            "Checkboxes, switches, and dropdowns.",
            selections,
        ));

        let feedback_buttons = row![
            button(theme, "Info")
                .variant(ButtonVariant::Secondary)
                .on_press(Message::ShowNotice(NoticeKind::Info)),
            button(theme, "Success")
                .variant(ButtonVariant::Secondary)
                .on_press(Message::ShowNotice(NoticeKind::Success)),
            button(theme, "Warning")
                .variant(ButtonVariant::Secondary)
                .on_press(Message::ShowNotice(NoticeKind::Warning)),
            button(theme, "Danger")
                .variant(ButtonVariant::Secondary)
                .on_press(Message::ShowNotice(NoticeKind::Danger)),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Sm));

        let feedback = column![
            feedback_buttons,
            loading_indicator(theme, "Loading workspace", Some(0.62)),
            error_message(
                theme,
                "Could not sync workspace",
                "The network is unavailable. Your changes remain on this device.",
                Some(
                    button(theme, "Retry")
                        .variant(ButtonVariant::Secondary)
                        .on_press(Message::Retry)
                        .into(),
                ),
            ),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Lg));

        sections.push(settings_section(
            theme,
            "Feedback",
            "Notifications, progress, and recoverable errors.",
            feedback,
        ));

        let empty = container(empty_state(
            theme,
            Icon::Note,
            "No documents yet",
            "Create a document or open an existing one to begin.",
            Some(
                button(theme, "Create document")
                    .variant(ButtonVariant::Primary)
                    .icon(Icon::Add)
                    .on_press(Message::ShowNotice(NoticeKind::Success))
                    .into(),
            ),
        ))
        .width(Length::Fill)
        .height(Length::Fixed(260.0 * theme.scale))
        .style({
            let card_theme = theme.clone();
            move |_iced_theme| softfern_ui::styles::card(&card_theme)
        });

        sections.push(settings_section(
            theme,
            "Empty state",
            "A centered placeholder with an optional action.",
            empty,
        ));

        let overlays = column![
            row![
                button(theme, "Show dialog")
                    .variant(ButtonVariant::Primary)
                    .on_press(Message::OpenDialog),
                button(theme, "Open context menu")
                    .variant(ButtonVariant::Secondary)
                    .icon(Icon::MoreHorizontal)
                    .on_press(Message::OpenContextMenu),
            ]
            .spacing(theme.space(softfern_ui::theme::Space::Sm)),
            widget::text(
                "Right-click anywhere in this card, or use the button, to open the context menu at the last pointer position."
            )
            .size(theme.font_size(softfern_ui::theme::TextRole::Body))
            .color(palette.text_secondary),
        ]
        .spacing(theme.space(softfern_ui::theme::Space::Md));

        let overlays = mouse_area(
            container(overlays)
                .width(Length::Fill)
                .padding(theme.space(softfern_ui::theme::Space::Lg))
                .style({
                    let panel_theme = theme.clone();
                    move |_iced_theme| softfern_ui::styles::panel(&panel_theme)
                }),
        )
        .on_right_press(Message::OpenContextMenu);

        sections.push(settings_section(
            theme,
            "Overlays",
            "Dialogs and context menus are layered over application content.",
            overlays,
        ));

        let content = column(sections)
            .spacing(theme.space(softfern_ui::theme::Space::Xl))
            .padding(iced::Padding::from([
                theme.space(softfern_ui::theme::Space::Xl),
                theme.space(softfern_ui::theme::Space::Xl),
            ]))
            .width(Length::Fill);

        scrollable(content).height(Length::Fill).into()
    }
}
