//! Spacing, radius, control, motion, and accessibility tokens.

use std::time::Duration;

/// The spacing scale, in logical pixels before interface scaling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spacing {
    /// Extra-small spacing.
    pub xs: f32,
    /// Small spacing.
    pub sm: f32,
    /// Medium spacing.
    pub md: f32,
    /// Large spacing.
    pub lg: f32,
    /// Extra-large spacing.
    pub xl: f32,
    /// Double extra-large spacing.
    pub xxl: f32,
    /// Section-level spacing.
    pub section: f32,
}

impl Spacing {
    /// Returns the value for a named spacing token.
    #[must_use]
    pub const fn get(self, token: Space) -> f32 {
        match token {
            Space::Xs => self.xs,
            Space::Sm => self.sm,
            Space::Md => self.md,
            Space::Lg => self.lg,
            Space::Xl => self.xl,
            Space::Xxl => self.xxl,
            Space::Section => self.section,
        }
    }
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 24.0,
            xxl: 32.0,
            section: 48.0,
        }
    }
}

/// One step in the spacing scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Space {
    /// 4 logical pixels.
    Xs,
    /// 8 logical pixels.
    Sm,
    /// 12 logical pixels.
    Md,
    /// 16 logical pixels.
    Lg,
    /// 24 logical pixels.
    Xl,
    /// 32 logical pixels.
    Xxl,
    /// 48 logical pixels.
    Section,
}

/// Corner radii, in logical pixels before interface scaling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Radii {
    /// Small controls and badges.
    pub sm: f32,
    /// Standard controls.
    pub md: f32,
    /// Cards and grouped surfaces.
    pub lg: f32,
    /// Dialogs and large panels.
    pub xl: f32,
    /// Fully rounded pills and avatars.
    pub pill: f32,
}

impl Radii {
    /// Returns the value for a named radius token.
    #[must_use]
    pub const fn get(self, token: RadiusToken) -> f32 {
        match token {
            RadiusToken::Sm => self.sm,
            RadiusToken::Md => self.md,
            RadiusToken::Lg => self.lg,
            RadiusToken::Xl => self.xl,
            RadiusToken::Pill => self.pill,
        }
    }
}

impl Default for Radii {
    fn default() -> Self {
        Self {
            sm: 6.0,
            md: 8.0,
            lg: 12.0,
            xl: 16.0,
            pill: 999.0,
        }
    }
}

/// One corner-radius token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RadiusToken {
    /// Small radius.
    Sm,
    /// Standard radius.
    Md,
    /// Large radius.
    Lg,
    /// Extra-large radius.
    Xl,
    /// Fully rounded.
    Pill,
}

/// Standard control sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlSize {
    /// Compact controls for toolbars.
    Small,
    /// The default control size.
    Medium,
    /// Prominent controls for primary actions.
    Large,
}

impl ControlSize {
    /// The unscaled control height in logical pixels.
    #[must_use]
    pub const fn height(self) -> f32 {
        match self {
            Self::Small => 28.0,
            Self::Medium => 36.0,
            Self::Large => 44.0,
        }
    }

    /// The unscaled icon size paired with the control.
    #[must_use]
    pub const fn icon_size(self) -> f32 {
        match self {
            Self::Small => 16.0,
            Self::Medium => 18.0,
            Self::Large => 20.0,
        }
    }
}

/// Animation durations.
///
/// Softfern does not animate every interaction. These tokens are available to
/// application-level transitions and are respected by helpers such as
/// [`crate::Theme::animation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Motion {
    /// Whether motion is enabled at the design-system level.
    pub enabled: bool,
    /// A short transition.
    pub fast: Duration,
    /// A standard transition.
    pub normal: Duration,
    /// A deliberate, larger transition.
    pub slow: Duration,
}

impl Motion {
    /// Returns the duration for a token, or zero when motion is disabled.
    #[must_use]
    pub const fn duration(self, token: MotionToken) -> Duration {
        if !self.enabled {
            return Duration::ZERO;
        }

        match token {
            MotionToken::Fast => self.fast,
            MotionToken::Normal => self.normal,
            MotionToken::Slow => self.slow,
        }
    }
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            enabled: true,
            fast: Duration::from_millis(120),
            normal: Duration::from_millis(180),
            slow: Duration::from_millis(320),
        }
    }
}

/// One animation duration token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotionToken {
    /// Short transition.
    Fast,
    /// Standard transition.
    Normal,
    /// Deliberate transition.
    Slow,
}

/// Accessibility preferences applied by the design system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Accessibility {
    /// Removes non-essential animation durations.
    pub reduced_motion: bool,
    /// A multiplier for all text sizes. `1.0` is normal.
    pub text_scale: f32,
    /// Strengthens borders and removes low-contrast muted text.
    pub high_contrast: bool,
    /// Shows a visible focus ring on controls that expose focus state.
    pub focus_visible: bool,
}

impl Default for Accessibility {
    fn default() -> Self {
        Self {
            reduced_motion: false,
            text_scale: 1.0,
            high_contrast: false,
            focus_visible: true,
        }
    }
}

impl Accessibility {
    /// Returns a configuration with increased text size.
    #[must_use]
    pub const fn large_text(mut self) -> Self {
        self.text_scale = 1.15;
        self
    }

    /// Limits the text scale to a safe, usable range.
    #[must_use]
    pub fn normalized(mut self) -> Self {
        self.text_scale = self.text_scale.clamp(0.8, 2.0);
        self
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::{Accessibility, ControlSize, Motion, MotionToken, Space, Spacing};
    use std::time::Duration;

    #[test]
    fn spacing_tokens_are_ordered() {
        let spacing = Spacing::default();
        assert!(spacing.xs < spacing.sm);
        assert!(spacing.sm < spacing.md);
        assert!(spacing.md < spacing.lg);
        assert!(spacing.section > spacing.xxl);
        assert_eq!(spacing.get(Space::Md), spacing.md);
    }

    #[test]
    fn control_sizes_grow() {
        assert!(ControlSize::Small.height() < ControlSize::Medium.height());
        assert!(ControlSize::Medium.height() < ControlSize::Large.height());
    }

    #[test]
    fn disabled_motion_is_zero() {
        let motion = Motion {
            enabled: false,
            ..Motion::default()
        };
        assert_eq!(motion.duration(MotionToken::Normal), Duration::ZERO);
    }

    #[test]
    fn text_scale_is_clamped() {
        let accessibility = Accessibility {
            text_scale: 99.0,
            ..Accessibility::default()
        }
        .normalized();
        assert_eq!(accessibility.text_scale, 2.0);
    }
}
