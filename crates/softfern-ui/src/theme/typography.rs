//! Typography roles and font configuration.

use iced::Font;

/// Font choices and text sizes for the interface.
///
/// Sizes are logical pixels before interface and accessibility scaling. The
/// default uses the platform system font. Applications can load a custom font
/// with Iced and set [`Typography::regular`] and the related fields to its
/// family.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Typography {
    /// Small supporting text.
    pub caption_size: f32,
    /// Standard body copy.
    pub body_size: f32,
    /// Control labels and form labels.
    pub label_size: f32,
    /// Section titles.
    pub title_size: f32,
    /// Page headings.
    pub heading_size: f32,
    /// Large display text.
    pub display_size: f32,
    /// The regular font.
    pub regular: Font,
    /// The medium-weight font.
    pub medium: Font,
    /// The semibold font.
    pub semibold: Font,
    /// The monospace font.
    pub monospace: Font,
}

impl Typography {
    /// Returns the size for a text role.
    #[must_use]
    pub const fn size(self, role: TextRole) -> f32 {
        match role {
            TextRole::Caption => self.caption_size,
            TextRole::Body => self.body_size,
            TextRole::Label => self.label_size,
            TextRole::Title => self.title_size,
            TextRole::Heading => self.heading_size,
            TextRole::Display => self.display_size,
        }
    }

    /// Returns the font for a text role.
    #[must_use]
    pub const fn font(self, role: TextRole) -> Font {
        match role {
            TextRole::Caption | TextRole::Body => self.regular,
            TextRole::Label => self.medium,
            TextRole::Title | TextRole::Heading | TextRole::Display => self.semibold,
        }
    }
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            caption_size: 12.0,
            body_size: 14.0,
            label_size: 13.0,
            title_size: 20.0,
            heading_size: 24.0,
            display_size: 32.0,
            regular: Font::DEFAULT,
            medium: Font {
                weight: iced::font::Weight::Medium,
                ..Font::DEFAULT
            },
            semibold: Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            },
            monospace: Font::MONOSPACE,
        }
    }
}

/// A semantic text role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextRole {
    /// Small supporting text.
    Caption,
    /// Standard body copy.
    Body,
    /// Control labels.
    Label,
    /// Section titles.
    Title,
    /// Page headings.
    Heading,
    /// Large display text.
    Display,
}

#[cfg(test)]
mod tests {
    use super::{TextRole, Typography};

    #[test]
    fn sizes_increase_by_role() {
        let typography = Typography::default();
        assert!(typography.size(TextRole::Caption) < typography.size(TextRole::Body));
        assert!(typography.size(TextRole::Title) < typography.size(TextRole::Heading));
        assert!(typography.size(TextRole::Heading) < typography.size(TextRole::Display));
    }

    #[test]
    fn custom_font_family_is_used() {
        let typography = Typography {
            regular: iced::Font::with_name("Example Sans"),
            ..Typography::default()
        };
        assert_eq!(
            typography.font(TextRole::Body).family,
            iced::font::Family::Name("Example Sans")
        );
    }
}
