//! A small, curated subset of Hugeicons Stroke Rounded icons.
//!
//! Every icon is bundled with the crate, so applications never download icons
//! at runtime and never need to maintain duplicate copies. The bundled artwork
//! is from the Hugeicons free icon set, which is MIT licensed. See
//! [`HUGEICONS_LICENSE`] and the repository's `THIRD_PARTY_LICENSES.md`.
//!
//! ```
//! use softfern_icons::Icon;
//!
//! assert_eq!(Icon::Search.name(), "search-01");
//! assert!(Icon::Search.svg().contains("<svg"));
//! ```
//!
//! With the default `iced` feature, icons can be rendered directly:
//!
//! ```no_run
//! # #[cfg(feature = "iced")]
//! # fn main() {
//! use softfern_icons::Icon;
//!
//! let color = iced::Color::from_rgb(0.2, 0.45, 0.3);
//! let _element: iced::Element<'static, ()> =
//!     Icon::Leaf.view(softfern_icons::size::MD, color);
//! # }
//! # #[cfg(not(feature = "iced"))]
//! # fn main() {}
//! ```
//!
//! Icon colors are applied by the renderer, so the same cached SVG handle works
//! for every theme. Applications that use another renderer can call
//! [`Icon::rendered_svg`] to substitute the source stroke color themselves.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// The MIT license text that covers the bundled Hugeicons artwork.
pub const HUGEICONS_LICENSE: &str = include_str!("../assets/HUGEICONS-LICENSE.md");

/// The upstream Hugeicons revision from which the bundled icons were taken.
pub const HUGEICONS_REVISION: &str = "d6da3bbb86dab22c2a6659430cce2782f699a115";

/// Common icon sizes in logical pixels before interface scaling.
pub mod size {
    /// Extra-small icons, suitable for dense inline content.
    pub const XS: f32 = 14.0;
    /// Small icons, suitable for compact controls.
    pub const SM: f32 = 16.0;
    /// Medium icons, the default for buttons and navigation.
    pub const MD: f32 = 20.0;
    /// Large icons, suitable for section headers.
    pub const LG: f32 = 24.0;
    /// Extra-large icons, suitable for empty states.
    pub const XL: f32 = 32.0;
}

/// Convenient names for the bundled icon sizes.
pub mod icon_size {
    pub use crate::size::{LG as LARGE, MD as MEDIUM, SM as SMALL, XL as EXTRA_LARGE, XS};
}

macro_rules! define_icons {
    ($($variant:ident => $file:literal),+ $(,)?) => {
        /// One bundled Hugeicons Stroke Rounded icon.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum Icon {
            $(
                #[doc = concat!("The `", $file, ".svg` icon.")]
                $variant,
            )+
        }

        impl Icon {
            /// Every bundled icon, in stable name order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// Returns the kebab-case icon name without the `.svg` extension.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $file),+
                }
            }

            /// Looks up an icon by name. A trailing `.svg` is accepted.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                let name = name.strip_suffix(".svg").unwrap_or(name);
                match name {
                    $($file => Some(Self::$variant),)+
                    _ => None,
                }
            }

            /// Returns the icon's stable index in [`Icon::ALL`].
            ///
            /// This is used by the lazy handle cache and is not part of the
            /// application-facing API contract.
            #[cfg(feature = "iced")]
            pub(crate) const fn index(self) -> usize {
                self as usize
            }

            /// Returns the original SVG source bundled at compile time.
            #[must_use]
            pub fn svg(self) -> &'static str {
                match self {
                    $(Self::$variant => include_str!(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/assets/icons/",
                        $file,
                        ".svg"
                    ))),+
                }
            }
        }
    };
}

define_icons! {
    Accessibility => "accessibility",
    Add => "add-01",
    Alert => "alert-circle",
    Archive => "archive",
    ArrowDown => "arrow-down-01",
    ArrowLeft => "arrow-left-01",
    ArrowRight => "arrow-right-01",
    ArrowUp => "arrow-up-01",
    ArrowUpRight => "arrow-up-right-01",
    Attachment => "attachment",
    Bell => "bell",
    Book => "book-01",
    Bookmark => "bookmark-01",
    Bug => "bug-01",
    Calculator => "calculator-01",
    Calendar => "calendar-01",
    Chart => "chart-line-data-01",
    CheckCircle => "checkmark-circle-01",
    CheckSquare => "checkmark-square-01",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUp => "chevron-up",
    Clock => "clock-01",
    Close => "cancel-01",
    Cloud => "cloud",
    Code => "code",
    Command => "command",
    Computer => "computer",
    Copy => "copy-01",
    Database => "database",
    Delete => "delete-01",
    Download => "download-01",
    Drag => "drag-02",
    Edit => "edit-01",
    ExternalLink => "external-link",
    Eye => "eye",
    File => "file-01",
    FileEdit => "file-edit",
    Filter => "filter",
    Flag => "flag-01",
    Folder => "folder-01",
    FolderAdd => "folder-add",
    FolderOpen => "folder-open",
    Globe => "globe",
    Grip => "grip",
    Help => "help-circle",
    History => "history",
    Home => "home-01",
    Image => "image-01",
    Info => "information-circle",
    Keyboard => "keyboard",
    Key => "key-01",
    Leaf => "leaf-01",
    Link => "link-01",
    Loading => "loading-03",
    Lock => "lock-key",
    Logout => "logout-01",
    Menu => "menu-01",
    Minus => "minus",
    Moon => "moon-01",
    MoreHorizontal => "more-horizontal",
    MoreVertical => "more-vertical",
    Music => "music-note-01",
    Note => "note-01",
    Notification => "notification-01",
    Palette => "palette",
    PanelLeft => "panel-left",
    PanelRight => "panel-right",
    Plant => "plant-01",
    Printer => "printer",
    Redo => "redo",
    Refresh => "refresh",
    Save => "save",
    Search => "search-01",
    Settings => "settings-01",
    Share => "share-01",
    Shield => "shield-01",
    SidebarLeft => "sidebar-left",
    Sliders => "sliders-horizontal",
    Sort => "arrow-up-down",
    Sparkles => "sparkles",
    Star => "star",
    Sun => "sun-01",
    Tag => "tag-01",
    Terminal => "terminal",
    TextFont => "text-font",
    Trash => "trash",
    Undo => "undo",
    Upload => "upload-01",
    User => "user",
    UserCircle => "user-circle",
    Users => "user-multiple",
    ViewOff => "view-off",
    Wifi => "wifi-01",
    WifiOff => "wifi-off-01",
}

impl Icon {
    /// Returns a copy of the SVG with the original stroke color replaced.
    ///
    /// This is useful for renderers that cannot apply a color filter. The
    /// `color` string is inserted verbatim and should be a CSS color such as
    /// `#2f7042`.
    #[must_use]
    pub fn rendered_svg(self, color: &str) -> String {
        self.svg().replace("#141B34", color)
    }

    /// Returns a cached Iced SVG handle for this icon.
    #[cfg(feature = "iced")]
    #[must_use]
    pub fn handle(self) -> iced::widget::svg::Handle {
        crate::handle(self)
    }

    /// Builds an Iced element displaying this icon.
    ///
    /// The icon inherits the supplied color, so a single cached SVG source can
    /// be reused across light and dark themes.
    #[cfg(feature = "iced")]
    pub fn view<'a, Message>(self, size: f32, color: iced::Color) -> iced::Element<'a, Message> {
        crate::view(self, size, color)
    }
}

/// The raw source color used by the upstream Hugeicons free assets.
pub const SOURCE_STROKE_COLOR: &str = "#141B34";

/// An Iced element displaying a bundled icon.
#[cfg(feature = "iced")]
pub fn view<'a, Message>(icon: Icon, size: f32, color: iced::Color) -> iced::Element<'a, Message> {
    use iced::Length;

    iced::widget::svg(handle(icon))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| iced::widget::svg::Style { color: Some(color) })
        .into()
}

/// Returns a cached Iced SVG handle for an icon.
///
/// Handles are created lazily, one icon at a time, so an application only pays
/// for the icons it actually renders. Iced's renderer also caches decoded
/// artwork by handle, so repeated views avoid both file access and re-decoding.
#[cfg(feature = "iced")]
#[must_use]
pub fn handle(icon: Icon) -> iced::widget::svg::Handle {
    use std::sync::OnceLock;

    // A const-initialized table: no initializer runs and no slot is filled
    // until that particular icon is first requested.
    static HANDLES: [OnceLock<iced::widget::svg::Handle>; Icon::ALL.len()] =
        [const { OnceLock::new() }; Icon::ALL.len()];

    HANDLES[icon.index()]
        .get_or_init(|| iced::widget::svg::Handle::from_memory(icon.svg().as_bytes()))
        .clone()
}

#[cfg(test)]
mod tests {
    use super::{Icon, SOURCE_STROKE_COLOR};

    #[test]
    fn all_icons_have_valid_svg_sources() {
        assert!(Icon::ALL.len() >= 90);

        for &icon in Icon::ALL {
            let svg = icon.svg();
            assert!(svg.trim_start().starts_with("<svg"), "{}", icon.name());
            assert!(svg.contains("</svg>"), "{}", icon.name());
            assert!(svg.contains(SOURCE_STROKE_COLOR), "{}", icon.name());
        }
    }

    #[test]
    fn names_round_trip() {
        for &icon in Icon::ALL {
            assert_eq!(Icon::from_name(icon.name()), Some(icon));
            assert_eq!(Icon::from_name(&format!("{}.svg", icon.name())), Some(icon));
        }

        assert_eq!(Icon::from_name("not-an-icon"), None);
    }

    #[test]
    fn rendered_svg_replaces_source_color() {
        let rendered = Icon::Search.rendered_svg("#112233");
        assert!(rendered.contains("#112233"));
        assert!(!rendered.contains(SOURCE_STROKE_COLOR));
    }

    #[test]
    fn license_is_bundled() {
        assert!(super::HUGEICONS_LICENSE.contains("MIT License"));
    }

    #[cfg(feature = "iced")]
    #[test]
    fn handles_are_cached() {
        let first = super::handle(Icon::Leaf);
        let second = super::handle(Icon::Leaf);
        assert_eq!(first.id(), second.id());
    }
}
