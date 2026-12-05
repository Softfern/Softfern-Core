//! Reusable Iced components built on the Softfern theme.

pub mod about;
pub mod button;
pub mod checkbox;
pub mod context_menu;
pub mod dialog;
pub mod dropdown;
pub mod empty_state;
pub mod error_message;
pub mod icon_button;
pub mod layout;
pub mod loading;
pub mod notification;
pub mod search_bar;
pub mod settings;
pub mod switch;
pub mod text;
pub mod text_input;
pub mod tooltip;

pub use about::{about_page, AboutInfo};
pub use button::{button, Button, ButtonVariant};
pub use checkbox::checkbox;
pub use context_menu::{context_menu, context_menu_layer, ContextMenu, ContextMenuItem};
pub use dialog::{dialog, modal};
pub use dropdown::dropdown;
pub use empty_state::empty_state;
pub use error_message::error_message;
pub use icon_button::{icon_button, IconButton};
pub use layout::{
    divider, horizontal_divider, page, sidebar, sidebar_with_width, toolbar, vertical_divider,
};
pub use loading::loading_indicator;
pub use notification::{notification, NotificationKind};
pub use search_bar::{search_bar, SearchBar};
pub use settings::{section_style, setting_row, settings_page, settings_section};
pub use switch::switch;
pub use text_input::text_input;
pub use tooltip::tooltip;
