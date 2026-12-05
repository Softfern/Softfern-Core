//! Semantic colors for light and dark interfaces.

#![allow(clippy::unreadable_literal)] // Six-digit color literals read naturally in RGB order.

use iced::Color;

/// A complete set of semantic interface colors.
///
/// Applications can edit fields directly or use [`Palette::with_accent`] to
/// derive a matching accent family from a single brand color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// The main window background.
    pub background: Color,
    /// A slightly recessed background for grouped regions.
    pub background_subtle: Color,
    /// The default surface for cards and controls.
    pub surface: Color,
    /// Surface color while hovered.
    pub surface_hover: Color,
    /// Surface color while pressed or selected.
    pub surface_active: Color,
    /// A raised surface for dialogs, menus, and tooltips.
    pub surface_elevated: Color,
    /// Primary text.
    pub text: Color,
    /// Secondary text for supporting copy.
    pub text_secondary: Color,
    /// Muted text for metadata and placeholders.
    pub text_muted: Color,
    /// Text drawn on the accent color.
    pub text_on_accent: Color,
    /// The primary accent color.
    pub accent: Color,
    /// The accent while hovered.
    pub accent_hover: Color,
    /// The accent while pressed.
    pub accent_pressed: Color,
    /// A faint accent tint for selected rows and badges.
    pub accent_subtle: Color,
    /// Default borders.
    pub border: Color,
    /// Stronger borders for emphasized controls.
    pub border_strong: Color,
    /// The visible keyboard focus ring.
    pub focus_ring: Color,
    /// Positive status color.
    pub success: Color,
    /// Positive status background tint.
    pub success_subtle: Color,
    /// Caution status color.
    pub warning: Color,
    /// Caution status background tint.
    pub warning_subtle: Color,
    /// Destructive or error status color.
    pub danger: Color,
    /// Destructive or error status background tint.
    pub danger_subtle: Color,
    /// Informational status color.
    pub info: Color,
    /// Informational status background tint.
    pub info_subtle: Color,
    /// The dimming layer behind modal dialogs.
    pub scrim: Color,
    /// Shadow color.
    pub shadow: Color,
}

impl Palette {
    /// The default light palette, with a deep fern-green accent.
    #[must_use]
    pub const fn light() -> Self {
        Self {
            background: rgb(0xF7F9F5),
            background_subtle: rgb(0xEFF3EC),
            surface: rgb(0xFFFFFF),
            surface_hover: rgb(0xF2F6EF),
            surface_active: rgb(0xE8F0E5),
            surface_elevated: rgb(0xFFFFFF),
            text: rgb(0x17211A),
            text_secondary: rgb(0x4A5A4E),
            text_muted: rgb(0x748177),
            text_on_accent: rgb(0xFFFFFF),
            accent: rgb(0x2F7044),
            accent_hover: rgb(0x28643B),
            accent_pressed: rgb(0x215632),
            accent_subtle: rgb(0xE2F0E7),
            border: rgb(0xDCE5D9),
            border_strong: rgb(0xC5D2C1),
            focus_ring: rgba(0x2F7044, 0.38),
            success: rgb(0x2C7A4B),
            success_subtle: rgb(0xE5F4EA),
            warning: rgb(0xA4670B),
            warning_subtle: rgb(0xFBF1DB),
            danger: rgb(0xB23A3A),
            danger_subtle: rgb(0xFBE8E8),
            info: rgb(0x2A629D),
            info_subtle: rgb(0xE5F0FA),
            scrim: rgba(0x0C120D, 0.46),
            shadow: rgba(0x101A12, 0.10),
        }
    }

    /// The default dark palette, with a soft fern-green accent.
    #[must_use]
    pub const fn dark() -> Self {
        Self {
            background: rgb(0x111612),
            background_subtle: rgb(0x171E18),
            surface: rgb(0x1A221B),
            surface_hover: rgb(0x222C24),
            surface_active: rgb(0x2A362C),
            surface_elevated: rgb(0x202923),
            text: rgb(0xEDF3EE),
            text_secondary: rgb(0xB6C2B8),
            text_muted: rgb(0x8B998D),
            text_on_accent: rgb(0x0B160E),
            accent: rgb(0x7CCB93),
            accent_hover: rgb(0x92D8A6),
            accent_pressed: rgb(0x68B77F),
            accent_subtle: rgb(0x233B2A),
            border: rgb(0x2C382E),
            border_strong: rgb(0x3E4D41),
            focus_ring: rgba(0x7CCB93, 0.52),
            success: rgb(0x6CCB92),
            success_subtle: rgb(0x1D3326),
            warning: rgb(0xE5B45F),
            warning_subtle: rgb(0x382D19),
            danger: rgb(0xF08A86),
            danger_subtle: rgb(0x3A2322),
            info: rgb(0x82B7EA),
            info_subtle: rgb(0x1C2C3B),
            scrim: rgba(0x000000, 0.62),
            shadow: rgba(0x000000, 0.42),
        }
    }

    /// Returns this palette with an accent family derived from `accent`.
    ///
    /// The hover and pressed colors move toward white or black based on the
    /// accent's brightness, so the result remains sensible in either theme.
    #[must_use]
    pub fn with_accent(mut self, accent: Color) -> Self {
        let direction = if relative_luminance(accent) > 0.55 {
            Color::WHITE
        } else {
            Color::BLACK
        };

        self.accent = accent;
        self.accent_hover = mix(accent, direction, 0.12);
        self.accent_pressed = mix(accent, direction, 0.22);
        self.accent_subtle = with_alpha(accent, 0.16);
        self.focus_ring = with_alpha(accent, 0.42);
        self
    }

    /// Strengthens borders and removes low-contrast muted text.
    #[must_use]
    pub const fn high_contrast(mut self) -> Self {
        self.text_muted = self.text_secondary;
        self.border = self.border_strong;
        self.border_strong = self.text;
        self.focus_ring = self.accent;
        self
    }
}

/// Converts one color toward another by a normalized ratio.
#[must_use]
pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    Color {
        r: from.r + (to.r - from.r) * amount,
        g: from.g + (to.g - from.g) * amount,
        b: from.b + (to.b - from.b) * amount,
        a: from.a + (to.a - from.a) * amount,
    }
}

/// Returns `color` with a different alpha channel.
#[must_use]
pub const fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// A rough perceived brightness in the `0.0..=1.0` range.
#[must_use]
pub fn relative_luminance(color: Color) -> f32 {
    0.299 * color.r + 0.587 * color.g + 0.114 * color.b
}

/// Chooses a dark or light text color for a background.
#[must_use]
pub fn readable_text(background: Color) -> Color {
    if relative_luminance(background) > 0.58 {
        rgb(0x101810)
    } else {
        Color::WHITE
    }
}

const fn rgb(hex: u32) -> Color {
    rgba(hex, 1.0)
}

const fn rgba(hex: u32, alpha: f32) -> Color {
    Color {
        r: ((hex >> 16) & 0xFF) as f32 / 255.0,
        g: ((hex >> 8) & 0xFF) as f32 / 255.0,
        b: (hex & 0xFF) as f32 / 255.0,
        a: alpha,
    }
}

#[cfg(test)]
mod tests {
    use super::{mix, readable_text, relative_luminance, Palette};
    use iced::Color;

    #[test]
    fn theme_palettes_have_contrasting_text() {
        assert!(relative_luminance(Palette::light().text) < 0.3);
        assert!(relative_luminance(Palette::light().background) > 0.8);
        assert!(relative_luminance(Palette::dark().text) > 0.8);
        assert!(relative_luminance(Palette::dark().background) < 0.2);
    }

    #[test]
    fn custom_accent_derives_related_colors() {
        let palette = Palette::light().with_accent(Color::from_rgb(0.1, 0.3, 0.8));
        assert_eq!(palette.accent, Color::from_rgb(0.1, 0.3, 0.8));
        assert_ne!(palette.accent_hover, palette.accent);
        assert!(palette.accent_subtle.a < 1.0);
    }

    #[test]
    fn mix_interpolates_channels() {
        let color = mix(Color::BLACK, Color::WHITE, 0.5);
        assert!((color.r - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn readable_text_flips_with_brightness() {
        assert!(relative_luminance(readable_text(Color::WHITE)) < 0.3);
        assert!(relative_luminance(readable_text(Color::BLACK)) > 0.9);
    }

    #[test]
    fn high_contrast_removes_muted_text() {
        let palette = Palette::light().high_contrast();
        assert_eq!(palette.text_muted, palette.text_secondary);
        assert_eq!(palette.border_strong, palette.text);
    }
}
