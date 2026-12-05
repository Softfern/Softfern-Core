//! Design tokens, light and dark themes, accessibility, and system theme
//! detection.
//!
//! The theme is plain data. Applications can clone it, edit public fields, or
//! use the `with_*` methods to build a branded variant. Components accept a
//! `&Theme` and never read global state.
//!
//! ```
//! use softfern_ui::theme::{Theme, ThemeMode, ThemePreference};
//!
//! let theme = Theme::resolve(ThemePreference::System, ThemeMode::Dark);
//! assert_eq!(theme.mode, ThemeMode::Dark);
//! assert!(theme.font_size(softfern_ui::theme::TextRole::Body) > 0.0);
//! ```

mod palette;
mod tokens;
mod typography;

pub use palette::{mix, readable_text, relative_luminance, with_alpha, Palette};
pub use tokens::{
    Accessibility, ControlSize, Motion, MotionToken, Radii, RadiusToken, Space, Spacing,
};
pub use typography::{TextRole, Typography};

use std::time::Duration;

use iced::Theme as IcedTheme;

/// Whether a theme uses light or dark tones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    /// Light interface colors.
    Light,
    /// Dark interface colors.
    Dark,
}

impl ThemeMode {
    /// Returns whether this is the dark mode.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    /// Converts to Iced's theme mode.
    #[must_use]
    pub const fn iced_mode(self) -> iced::theme::Mode {
        match self {
            Self::Light => iced::theme::Mode::Light,
            Self::Dark => iced::theme::Mode::Dark,
        }
    }
}

impl From<iced::theme::Mode> for ThemeMode {
    fn from(mode: iced::theme::Mode) -> Self {
        match mode {
            iced::theme::Mode::Dark => Self::Dark,
            iced::theme::Mode::Light | iced::theme::Mode::None => Self::Light,
        }
    }
}

impl std::fmt::Display for ThemeMode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        })
    }
}

/// The user's theme preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemePreference {
    /// Always use light colors.
    Light,
    /// Always use dark colors.
    Dark,
    /// Follow the operating system. This is the default.
    #[default]
    System,
}

impl ThemePreference {
    /// Resolves the preference against the current system mode.
    #[must_use]
    pub const fn resolve(self, system_mode: ThemeMode) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
            Self::System => system_mode,
        }
    }
}

impl std::fmt::Display for ThemePreference {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        })
    }
}

/// The complete visual configuration passed to Softfern components.
///
/// ```
/// use softfern_ui::theme::{Theme, ThemePreference};
///
/// let theme = Theme::light()
///     .with_accent(iced::Color::from_rgb(0.14, 0.42, 0.63))
///     .with_interface_scale(1.15);
///
/// assert!(theme.space(softfern_ui::theme::Space::Md) > 12.0);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Light or dark mode.
    pub mode: ThemeMode,
    /// Semantic colors.
    pub palette: Palette,
    /// Fonts and text sizes.
    pub typography: Typography,
    /// Spacing scale.
    pub spacing: Spacing,
    /// Corner radii.
    pub radii: Radii,
    /// Animation durations.
    pub motion: Motion,
    /// Accessibility preferences.
    pub accessibility: Accessibility,
    /// Interface scale applied to spacing, radii, controls, and text.
    pub scale: f32,
}

impl Theme {
    /// The smallest accepted interface scale.
    pub const MIN_SCALE: f32 = 0.8;
    /// The largest accepted interface scale.
    pub const MAX_SCALE: f32 = 2.0;

    /// The default light theme with a deep fern-green accent.
    #[must_use]
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            palette: Palette::light(),
            typography: Typography::default(),
            spacing: Spacing::default(),
            radii: Radii::default(),
            motion: Motion::default(),
            accessibility: Accessibility::default(),
            scale: 1.0,
        }
    }

    /// The default dark theme with a soft fern-green accent.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            palette: Palette::dark(),
            typography: Typography::default(),
            spacing: Spacing::default(),
            radii: Radii::default(),
            motion: Motion::default(),
            accessibility: Accessibility::default(),
            scale: 1.0,
        }
    }

    /// Creates the default theme for a mode.
    #[must_use]
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    /// Resolves a preference using the current system mode.
    #[must_use]
    pub fn resolve(preference: ThemePreference, system_mode: ThemeMode) -> Self {
        Self::for_mode(preference.resolve(system_mode))
    }

    /// Replaces the accent color and derives hover, pressed, subtle, and focus
    /// variants.
    #[must_use]
    pub fn with_accent(mut self, accent: iced::Color) -> Self {
        self.palette = self.palette.with_accent(accent);
        self
    }

    /// Replaces the entire color palette.
    #[must_use]
    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    /// Replaces typography settings.
    #[must_use]
    pub fn with_typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }

    /// Replaces the spacing scale.
    #[must_use]
    pub fn with_spacing(mut self, spacing: Spacing) -> Self {
        self.spacing = spacing;
        self
    }

    /// Replaces corner radii.
    #[must_use]
    pub fn with_radii(mut self, radii: Radii) -> Self {
        self.radii = radii;
        self
    }

    /// Replaces motion settings.
    #[must_use]
    pub fn with_motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    /// Replaces accessibility preferences.
    #[must_use]
    pub fn with_accessibility(mut self, accessibility: Accessibility) -> Self {
        self.accessibility = accessibility.normalized();
        self
    }

    /// Sets the interface scale, clamped to [`Theme::MIN_SCALE`] and
    /// [`Theme::MAX_SCALE`].
    #[must_use]
    pub fn with_interface_scale(mut self, scale: f32) -> Self {
        self.scale = if scale.is_finite() {
            scale.clamp(Self::MIN_SCALE, Self::MAX_SCALE)
        } else {
            1.0
        };
        self
    }

    /// Returns the effective palette after applying accessibility preferences.
    #[must_use]
    pub fn ui_palette(&self) -> Palette {
        if self.accessibility.high_contrast {
            self.palette.high_contrast()
        } else {
            self.palette
        }
    }

    /// Returns a scaled spacing value.
    #[must_use]
    pub fn space(&self, token: Space) -> f32 {
        self.spacing.get(token) * self.scale
    }

    /// Returns a scaled corner radius.
    #[must_use]
    pub fn radius(&self, token: RadiusToken) -> f32 {
        self.radii.get(token) * self.scale
    }

    /// Returns a scaled control height.
    #[must_use]
    pub fn control_height(&self, size: ControlSize) -> f32 {
        size.height() * self.scale
    }

    /// Returns a scaled icon size for a control.
    #[must_use]
    pub fn control_icon_size(&self, size: ControlSize) -> f32 {
        size.icon_size() * self.scale
    }

    /// Returns a scaled font size for a text role.
    ///
    /// Both interface scaling and the accessibility text scale are applied.
    #[must_use]
    pub fn font_size(&self, role: TextRole) -> f32 {
        self.typography.size(role) * self.scale * self.accessibility.text_scale.clamp(0.8, 2.0)
    }

    /// Returns the font for a text role.
    #[must_use]
    pub const fn font(&self, role: TextRole) -> iced::Font {
        self.typography.font(role)
    }

    /// Returns a duration after applying reduced-motion settings.
    #[must_use]
    pub fn animation(&self, token: MotionToken) -> Duration {
        if self.accessibility.reduced_motion {
            Duration::ZERO
        } else {
            self.motion.duration(token)
        }
    }

    /// Converts the theme into an Iced theme for built-in widgets, cursors, and
    /// text menus.
    ///
    /// Softfern components use their own semantic colors, but this keeps
    /// standard Iced controls visually compatible.
    #[must_use]
    pub fn iced_theme(&self) -> IcedTheme {
        let palette = self.ui_palette();
        IcedTheme::custom(
            format!(
                "Fern {}",
                match self.mode {
                    ThemeMode::Light => "Light",
                    ThemeMode::Dark => "Dark",
                }
            ),
            iced::theme::Palette {
                background: palette.background,
                text: palette.text,
                primary: palette.accent,
                success: palette.success,
                warning: palette.warning,
                danger: palette.danger,
            },
        )
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

/// Returns the current system theme.
///
/// Attach the returned task in your Iced application's boot function. Until it
/// completes, use [`ThemeMode::Light`] or a persisted theme preference.
pub fn system_theme() -> iced::Task<ThemeMode> {
    iced::system::theme().map(ThemeMode::from)
}

/// Subscribes to operating-system theme changes.
///
/// Map the subscription into your application message type:
///
/// ```no_run
/// #[derive(Clone, Debug)]
/// enum Message {
///     SystemTheme(softfern_ui::theme::ThemeMode),
/// }
///
/// fn subscription() -> iced::Subscription<Message> {
///     softfern_ui::theme::system_theme_changes().map(Message::SystemTheme)
/// }
/// ```
pub fn system_theme_changes() -> iced::Subscription<ThemeMode> {
    iced::system::theme_changes().map(ThemeMode::from)
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::{Accessibility, Space, TextRole, Theme, ThemeMode, ThemePreference};

    #[test]
    fn preference_resolution() {
        assert_eq!(
            ThemePreference::Light.resolve(ThemeMode::Dark),
            ThemeMode::Light
        );
        assert_eq!(
            ThemePreference::Dark.resolve(ThemeMode::Light),
            ThemeMode::Dark
        );
        assert_eq!(
            ThemePreference::System.resolve(ThemeMode::Dark),
            ThemeMode::Dark
        );
    }

    #[test]
    fn scale_affects_tokens() {
        let theme = Theme::light().with_interface_scale(1.5);
        assert_eq!(theme.space(Space::Lg), 24.0);
        assert_eq!(
            theme.font_size(TextRole::Body),
            theme.typography.body_size * 1.5
        );
    }

    #[test]
    fn scale_is_clamped_and_nan_safe() {
        assert_eq!(
            Theme::light().with_interface_scale(100.0).scale,
            Theme::MAX_SCALE
        );
        assert_eq!(
            Theme::light().with_interface_scale(-10.0).scale,
            Theme::MIN_SCALE
        );
        assert_eq!(Theme::light().with_interface_scale(f32::NAN).scale, 1.0);
    }

    #[test]
    fn accessibility_scales_text_and_motion() {
        let theme = Theme::light().with_accessibility(Accessibility {
            text_scale: 1.5,
            reduced_motion: true,
            ..Accessibility::default()
        });
        assert!(theme.font_size(TextRole::Body) > Theme::light().font_size(TextRole::Body));
        assert_eq!(
            theme.animation(super::MotionToken::Normal),
            std::time::Duration::ZERO
        );
    }

    #[test]
    fn high_contrast_is_applied_to_ui_palette() {
        let theme = Theme::light().with_accessibility(Accessibility {
            high_contrast: true,
            ..Accessibility::default()
        });
        assert_eq!(theme.ui_palette().border, theme.palette.border_strong);
    }

    #[test]
    fn iced_theme_is_custom_and_named() {
        let theme = Theme::dark();
        let iced = theme.iced_theme();
        assert_eq!(iced.to_string(), "Fern Dark");
    }

    #[test]
    fn accent_is_applied() {
        let theme = Theme::light().with_accent(iced::Color::from_rgb(0.2, 0.4, 0.6));
        assert_eq!(theme.palette.accent, iced::Color::from_rgb(0.2, 0.4, 0.6));
    }
}
