//! Type scale.

use rune::TextStyle;

/// Named text styles. Every role carries size, weight, line height and tracking so components
/// never invent ad-hoc type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
    /// Page-level display numbers and hero titles (28 / 640).
    pub display: TextStyle,
    /// Dialog and page titles (20 / 620).
    pub title: TextStyle,
    /// Section headings (16 / 600).
    pub heading: TextStyle,
    /// Card and group headings (14 / 600).
    pub subheading: TextStyle,
    /// Long-form body copy (14 / 420).
    pub body: TextStyle,
    /// Emphasis inside body copy (14 / 560).
    pub body_strong: TextStyle,
    /// Default interface text (13 / 440).
    pub ui: TextStyle,
    /// Emphasis inside interface text (13 / 560).
    pub ui_strong: TextStyle,
    /// Form labels (13 / 540).
    pub label: TextStyle,
    /// Secondary interface text (12 / 440).
    pub small: TextStyle,
    /// Emphasis inside secondary text (12 / 560).
    pub small_strong: TextStyle,
    /// Badges, captions and overlines (11 / 520).
    pub caption: TextStyle,
    /// Monospaced code and tokens (12 / 430).
    pub mono: TextStyle,
}

impl Default for Typography {
    fn default() -> Self {
        let s = |size: f32, weight: f32, lh: f32| TextStyle::new(size, weight).lh(lh);
        Self {
            display: s(28.0, 640.0, 34.0).tracking(-0.4),
            title: s(20.0, 620.0, 26.0).tracking(-0.2),
            heading: s(16.0, 600.0, 22.0).tracking(-0.1),
            subheading: s(14.0, 600.0, 20.0).tracking(-0.05),
            body: s(14.0, 420.0, 21.0),
            body_strong: s(14.0, 560.0, 21.0).tracking(-0.05),
            ui: s(13.0, 440.0, 18.0),
            ui_strong: s(13.0, 560.0, 18.0).tracking(-0.02),
            label: s(13.0, 540.0, 18.0).tracking(-0.02),
            small: s(12.0, 440.0, 16.0),
            small_strong: s(12.0, 560.0, 16.0).tracking(0.01),
            caption: s(11.0, 520.0, 14.0).tracking(0.03),
            mono: TextStyle::new(12.0, 430.0).mono().lh(18.0),
        }
    }
}
