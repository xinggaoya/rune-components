//! Size, radius, spacing, elevation and motion scales.

use rune::{El, Shadow, Spring};

/// Five control sizes shared by every interactive component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ControlSize {
    /// 24 pt controls: dense toolbars, inline chips.
    Mini,
    /// 28 pt controls.
    Small,
    /// 32 pt controls: the default.
    #[default]
    Regular,
    /// 40 pt controls: touch-friendly forms.
    Large,
    /// 48 pt controls: hero actions and search fields.
    ExtraLarge,
}

/// One value per [`ControlSize`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BySize<T> {
    pub mini: T,
    pub small: T,
    pub regular: T,
    pub large: T,
    pub extra_large: T,
}

impl<T: Copy> BySize<T> {
    /// The value for `size`.
    pub fn get(&self, size: ControlSize) -> T {
        match size {
            ControlSize::Mini => self.mini,
            ControlSize::Small => self.small,
            ControlSize::Regular => self.regular,
            ControlSize::Large => self.large,
            ControlSize::ExtraLarge => self.extra_large,
        }
    }
}

/// Corner radius scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radius {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
}

impl Radius {
    /// Capsule corners.
    pub const FULL: f32 = 999.0;
}

/// Spacing scale (4 pt grid with a 2 pt half step).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
}

impl Default for Spacing {
    fn default() -> Self {
        Self { xxs: 2.0, xs: 4.0, sm: 8.0, md: 12.0, lg: 16.0, xl: 24.0, xxl: 32.0 }
    }
}

/// Shadow stacks for the three elevation levels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Elevation {
    /// Cards and raised controls.
    pub raised: Vec<Shadow>,
    /// Popovers, menus, tooltips.
    pub floating: Vec<Shadow>,
    /// Dialogs and other modal surfaces.
    pub overlay: Vec<Shadow>,
}

/// Which shadow stack to paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElevationLevel {
    None,
    Raised,
    Floating,
    Overlay,
}

impl Elevation {
    /// Shadow layers for `level`.
    pub fn layers(&self, level: ElevationLevel) -> &[Shadow] {
        match level {
            ElevationLevel::None => &[],
            ElevationLevel::Raised => &self.raised,
            ElevationLevel::Floating => &self.floating,
            ElevationLevel::Overlay => &self.overlay,
        }
    }

    /// Paints `level`'s shadow layers onto `el`.
    pub fn apply(&self, mut el: El, level: ElevationLevel) -> El {
        for s in self.layers(level) {
            el = el.box_shadow(*s);
        }
        el
    }
}

/// Motion tokens as analytic springs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Control feedback: checkbox ticks, switch thumbs, hover colour changes.
    pub control: Spring,
    /// Overlays opening and closing.
    pub overlay: Spring,
    /// Disclosure expansions and collapses.
    pub disclosure: Spring,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            control: Spring::new(0.16, 0.0),
            overlay: Spring::new(0.20, 0.0),
            disclosure: Spring::new(0.26, 0.0),
        }
    }
}

/// Component metrics a theme can override without touching component code.
#[derive(Clone, Debug, PartialEq)]
pub struct Metrics {
    pub button_height: BySize<f32>,
    pub button_padding_x: BySize<f32>,
    pub icon_button_size: BySize<f32>,
    pub field_height: BySize<f32>,
    pub field_padding_x: BySize<f32>,
    pub icon_size: BySize<f32>,
    pub font_size: BySize<f32>,
    /// Checkbox edge length.
    pub checkbox_size: f32,
    /// Switch track width and height.
    pub switch_width: f32,
    pub switch_height: f32,
    /// Switch thumb diameter.
    pub switch_knob: f32,
    /// Slider track thickness and thumb diameter.
    pub slider_track: f32,
    pub slider_thumb: f32,
    pub badge_height: f32,
    pub badge_padding_x: f32,
    /// Keyboard focus ring width and offset.
    pub focus_ring_width: f32,
    pub focus_ring_offset: f32,
}

impl Default for Metrics {
    fn default() -> Self {
        let heights = |mini, small, regular, large, xl| BySize {
            mini,
            small,
            regular,
            large,
            extra_large: xl,
        };
        Self {
            button_height: heights(24.0, 28.0, 32.0, 40.0, 48.0),
            button_padding_x: heights(8.0, 11.0, 14.0, 18.0, 22.0),
            icon_button_size: heights(24.0, 28.0, 32.0, 40.0, 48.0),
            field_height: heights(24.0, 28.0, 32.0, 40.0, 48.0),
            field_padding_x: heights(8.0, 10.0, 12.0, 14.0, 18.0),
            icon_size: heights(12.0, 14.0, 16.0, 18.0, 20.0),
            font_size: heights(11.0, 12.0, 13.0, 14.0, 15.0),
            checkbox_size: 18.0,
            switch_width: 36.0,
            switch_height: 20.0,
            switch_knob: 16.0,
            slider_track: 4.0,
            slider_thumb: 16.0,
            badge_height: 20.0,
            badge_padding_x: 7.0,
            focus_ring_width: 2.0,
            focus_ring_offset: 2.0,
        }
    }
}
