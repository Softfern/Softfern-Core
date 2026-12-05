//! A calm, accessible design system for desktop applications built with Iced.
//!
//! Softfern UI provides:
//!
//! - light, dark, and system-following themes with a fern-green default accent;
//! - design tokens for color, typography, spacing, radii, motion, accessibility,
//!   and interface scaling;
//! - reusable buttons, inputs, search bars, selection controls, dropdowns,
//!   sidebars, toolbars, dialogs, tooltips, notifications, loading states,
//!   settings pages, about pages, empty states, error messages, and context
//!   menus;
//! - a curated, locally bundled Hugeicons icon set through `softfern-icons`.
//!
//! All components take a [`Theme`] reference and return ordinary Iced widgets,
//! so they compose with application-defined state and messages. There is no
//! global theme singleton.
//!
//! ```
//! use softfern_ui::button;
//! use softfern_ui::theme::{Theme, ThemeMode};
//!
//! #[derive(Clone)]
//! enum Message {
//!     Save,
//! }
//!
//! fn view(theme: &Theme) -> iced::Element<'_, Message> {
//!     button(theme, "Save")
//!         .variant(softfern_ui::ButtonVariant::Primary)
//!         .on_press(Message::Save)
//!         .into()
//! }
//!
//! let theme = Theme::for_mode(ThemeMode::Dark);
//! let _ = view(&theme);
//! ```
//!
//! # Accessibility
//!
//! Text sizes and spacing respect the interface scale. Configure
//! [`theme::Accessibility`] for reduced motion, larger text, high contrast, and
//! focus visibility. The components expose native Iced focus behavior where
//! the underlying widget supports it.
//!
//! # Privacy
//!
//! This crate performs no network requests and contains no telemetry.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod components;
pub mod styles;
pub mod theme;

pub use components::*;
pub use theme::{Theme, ThemeMode, ThemePreference};

pub use softfern_icons as icons;
pub use softfern_icons::Icon;

/// An Iced element using the default Softfern theme and renderer types.
pub type Element<'a, Message> = iced::Element<'a, Message>;

/// Commonly used Softfern UI types and constructors.
pub mod prelude {
    pub use crate::components::{
        button, checkbox, context_menu, context_menu_layer, dialog, dropdown, empty_state,
        error_message, icon_button, loading_indicator, modal, notification, page, search_bar,
        setting_row, settings_page, settings_section, sidebar, switch, text_input, toolbar,
        tooltip,
    };
    pub use crate::theme::{
        Accessibility, ControlSize, Space, TextRole, Theme, ThemeMode, ThemePreference,
    };
    pub use crate::ButtonVariant;
    pub use softfern_icons::Icon;
}
