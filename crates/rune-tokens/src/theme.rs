//! The [`Theme`] bundle and the built-in light / dark themes.

use rune::{Color, El, Shadow, TextStyle};

use crate::color::{Palette, PaletteSeed, Tone, ToneColors};
#[cfg(feature = "kit")]
use crate::color::StatusPalette;
use crate::labels::Labels;
use crate::scale::{ControlSize, Elevation, ElevationLevel, Metrics, Motion, Radius, Spacing};
use crate::typography::Typography;

fn c(s: &str) -> Color {
    rune::hex(s).expect("valid hex colour")
}

fn shadow(x: f32, y: f32, blur: f32, color: Color) -> Shadow {
    Shadow { x, y, blur, spread: 0.0, color, inset: false }
}

/// Complete design-token bundle read by every `rune-components` component.
#[derive(Clone, Debug)]
pub struct Theme {
    /// Display name, e.g. `"Aurora Dark"`.
    pub name: String,
    /// Whether this is a dark theme.
    pub dark: bool,
    pub colors: Palette,
    pub typography: Typography,
    pub radius: Radius,
    pub spacing: Spacing,
    pub elevation: Elevation,
    pub motion: Motion,
    pub metrics: Metrics,
    pub labels: Labels,
}

impl Theme {
    /// Built-in light theme ("Aurora Light").
    pub fn light() -> Theme {
        let mut t = Theme::from_palette(PaletteSeed { bg: c("#f8f9fd"), fg: c("#101221"), accent: c("#4f5bf0") });
        t.name = "Aurora Light".to_owned();
        t.dark = false;
        t.colors.canvas = c("#f8f9fd");
        t.colors.surface = c("#ffffff");
        t.colors.surface_raised = c("#ffffff");
        t.colors.surface_sunken = c("#eff1f8");
        t.colors.surface_hover = c("#eef0f7");
        t.colors.surface_active = c("#e4e7f3");
        t.colors.overlay = c("#ffffff");
        t.colors.accent_soft = c("#f0f0fd");
        t.colors.accent_soft_hover = c("#e4e5fc");
        t
    }

    /// Built-in dark theme ("Aurora Dark").
    pub fn dark() -> Theme {
        let mut t = Theme::from_palette(PaletteSeed { bg: c("#080a10"), fg: c("#edeff7"), accent: c("#5662ee") });
        t.name = "Aurora Dark".to_owned();
        t.dark = true;
        t.colors.canvas = c("#080a10");
        t.colors.surface = c("#10131f");
        t.colors.surface_raised = c("#161a2b");
        t.colors.surface_sunken = c("#0c0f18");
        t.colors.surface_hover = c("#1c2136");
        t.colors.surface_active = c("#252b47");
        t.colors.overlay = c("#161a2b");
        t.colors.accent_soft = c("#282e71");
        t.colors.accent_soft_hover = c("#303889");
        t.elevation = Elevation {
            raised: vec![shadow(0.0, 1.0, 2.0, Color::BLACK.alpha(0.28))],
            floating: vec![
                shadow(0.0, 4.0, 12.0, Color::BLACK.alpha(0.36)),
                shadow(0.0, 1.0, 2.0, Color::BLACK.alpha(0.30)),
            ],
            overlay: vec![
                shadow(0.0, 12.0, 32.0, Color::BLACK.alpha(0.46)),
                shadow(0.0, 2.0, 6.0, Color::BLACK.alpha(0.32)),
            ],
        };
        t
    }

    /// Builds a complete theme from three seed colours, then optionally pins brand tokens.
    pub fn from_palette(seed: PaletteSeed) -> Theme {
        let dark = seed.bg.luminance() < 0.35;
        let colors = Palette::derive(seed);
        let ring = seed.accent.alpha(0.22);
        let elevation = if dark {
            Elevation {
                raised: vec![shadow(0.0, 1.0, 2.0, Color::BLACK.alpha(0.30))],
                floating: vec![shadow(0.0, 5.0, 14.0, Color::BLACK.alpha(0.38))],
                overlay: vec![shadow(0.0, 14.0, 36.0, Color::BLACK.alpha(0.48))],
            }
        } else {
            Elevation {
                raised: vec![shadow(0.0, 1.0, 2.0, ring)],
                floating: vec![
                    shadow(0.0, 4.0, 14.0, ring),
                    shadow(0.0, 1.0, 3.0, Color::BLACK.alpha(0.06)),
                ],
                overlay: vec![
                    shadow(0.0, 16.0, 40.0, Color::BLACK.alpha(0.18)),
                    shadow(0.0, 2.0, 6.0, Color::BLACK.alpha(0.06)),
                ],
            }
        };
        Theme {
            name: if dark { "Custom Dark".to_owned() } else { "Custom Light".to_owned() },
            dark,
            colors,
            typography: Typography::default(),
            radius: Radius { xs: 4.0, sm: 6.0, md: 8.0, lg: 12.0, xl: 16.0 },
            spacing: Spacing::default(),
            elevation,
            motion: Motion::default(),
            metrics: Metrics::default(),
            labels: Labels::default(),
        }
    }

    /// Imports colours, radii, elevation and type from a `rune-kit` [`Kit`] so both component
    /// libraries can share one window and one look.
    #[cfg(feature = "kit")]
    pub fn from_kit(kit: &rune_kit_core::Kit) -> Theme {
        use rune_kit_core::StateColors;
        let kc = &kit.c;
        let dark = kit.dark;
        let accent = kc.bg_accent;
        let surface = kc.bg_base;
        let status = |s: StateColors| StatusPalette {
            fg: s.fg,
            bg: s.bg,
            border: s.border,
            solid: s.icon,
            on_solid: crate::color::on_color(s.icon),
        };
        let colors = Palette {
            canvas: kc.page,
            surface,
            surface_raised: kc.layer_01,
            surface_sunken: kc.layer_02,
            surface_hover: kc.surface_hover,
            surface_active: kc.layer_02.mix(kc.text_base, 0.06),
            surface_disabled: kc.surface_disabled,
            overlay: kc.surface_float,
            hover: kc.hover,
            active: kc.pressed,
            scrim: kc.scrim,
            text: kc.text_base,
            text_muted: kc.text_muted,
            text_subtle: kc.text_faint,
            text_disabled: kc.text_faint,
            text_on_accent: crate::color::on_color(accent),
            text_accent: kc.text_accent,
            border_subtle: kc.border_weak,
            border: kc.border_base,
            border_strong: kc.border_strong,
            border_focus: kc.border_focus,
            border_disabled: kc.border_disabled,
            accent,
            accent_hover: accent.mix(if dark { Color::WHITE } else { Color::BLACK }, 0.12),
            accent_active: accent.mix(Color::BLACK, 0.14),
            accent_soft: kc.layer_02.mix(accent, if dark { 0.18 } else { 0.12 }),
            accent_soft_hover: kc.layer_02.mix(accent, if dark { 0.28 } else { 0.20 }),
            selection: accent.alpha(0.32),
            track: kc.border_strong,
            knob: kc.knob_on,
            success: status(kc.success),
            warning: status(kc.warning),
            danger: status(kc.danger),
            info: status(kc.info),
        };
        let ty = &kit.ty;
        let typography = Typography {
            display: TextStyle::new(28.0, 640.0).lh(34.0),
            title: TextStyle::new(20.0, 620.0).lh(26.0),
            heading: TextStyle::new(16.0, 600.0).lh(22.0),
            subheading: ty.body_medium,
            body: ty.body,
            body_strong: ty.body_medium,
            ui: ty.ui,
            ui_strong: ty.ui_medium,
            label: ty.text_small_medium,
            small: ty.text_xsmall,
            small_strong: ty.text_xsmall_medium,
            caption: ty.small,
            mono: ty.mono,
        };
        Theme {
            name: if dark { "rune-kit Dark".to_owned() } else { "rune-kit Light".to_owned() },
            dark,
            colors,
            typography,
            radius: Radius {
                xs: kit.radius.xs,
                sm: kit.radius.sm,
                md: kit.radius.md,
                lg: kit.radius.lg,
                xl: kit.radius.xl,
            },
            spacing: Spacing::default(),
            elevation: Elevation {
                raised: kit.elevation.raised.clone(),
                floating: kit.elevation.floating.clone(),
                overlay: kit.elevation.overlay.clone(),
            },
            motion: Motion::default(),
            metrics: Metrics::default(),
            labels: Labels::default(),
        }
    }

    /// Resolved colours for a semantic [`Tone`].
    pub fn tone(&self, tone: Tone) -> ToneColors {
        self.colors.tone(tone)
    }

    /// Height of a push button at `size`.
    pub fn button_height(&self, size: ControlSize) -> f32 {
        self.metrics.button_height.get(size)
    }

    /// Horizontal padding inside a push button at `size`.
    pub fn button_padding_x(&self, size: ControlSize) -> f32 {
        self.metrics.button_padding_x.get(size)
    }

    /// Edge length of a square icon button at `size`.
    pub fn icon_button_size(&self, size: ControlSize) -> f32 {
        self.metrics.icon_button_size.get(size)
    }

    /// Height of a single-line input field at `size`.
    pub fn field_height(&self, size: ControlSize) -> f32 {
        self.metrics.field_height.get(size)
    }

    /// Horizontal padding inside an input field at `size`.
    pub fn field_padding_x(&self, size: ControlSize) -> f32 {
        self.metrics.field_padding_x.get(size)
    }

    /// Default icon side inside controls at `size`.
    pub fn icon_size(&self, size: ControlSize) -> f32 {
        self.metrics.icon_size.get(size)
    }

    /// Control corner radius at `size`.
    pub fn control_radius(&self, size: ControlSize) -> f32 {
        match size {
            ControlSize::Mini | ControlSize::Small => self.radius.sm,
            ControlSize::Regular => self.radius.md,
            ControlSize::Large | ControlSize::ExtraLarge => self.radius.lg,
        }
    }

    /// Text style for control labels at `size`.
    pub fn control_font(&self, size: ControlSize) -> TextStyle {
        match size {
            ControlSize::Mini | ControlSize::Small => self.typography.small_strong,
            ControlSize::Regular => self.typography.ui_strong,
            ControlSize::Large | ControlSize::ExtraLarge => self.typography.body_strong,
        }
    }

    /// Applies the keyboard focus ring to `el`.
    pub fn focus(&self, el: El) -> El {
        el.focus_ring(self.metrics.focus_ring_width, self.metrics.focus_ring_offset, self.colors.border_focus)
    }

    /// Paints `level`'s elevation shadow layers onto `el`.
    pub fn elevate(&self, el: El, level: ElevationLevel) -> El {
        self.elevation.apply(el, level)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::light()
    }
}

#[cfg(test)]
mod theme_tests {
    use super::*;

    #[test]
    fn builtin_themes_keep_text_readable() {
        for theme in [Theme::light(), Theme::dark()] {
            let colors = &theme.colors;
            assert!(colors.text.contrast(colors.surface) >= 7.0);
            assert!(colors.text_muted.contrast(colors.surface) >= 4.5);
            assert!(colors.text_subtle.contrast(colors.surface) >= 3.5);
            assert!(colors.text_accent.contrast(colors.surface) >= 4.5);
            assert!(colors.text_accent.contrast(colors.accent_soft) >= 4.4);
            assert!(colors.text_on_accent.contrast(colors.accent) >= 4.5);
            for status in [colors.success, colors.warning, colors.danger, colors.info] {
                assert!(status.fg.contrast(colors.surface) >= 4.5);
                assert!(status.on_solid.contrast(status.solid) >= 4.5);
            }
        }
    }

    #[test]
    fn builtin_themes_keep_surface_hierarchy() {
        let light = Theme::light();
        let dark = Theme::dark();
        assert!(!light.dark && dark.dark);
        assert!(light.colors.canvas.luminance() < light.colors.surface.luminance());
        assert!(dark.colors.canvas.luminance() < dark.colors.surface.luminance());
        assert!(dark.colors.surface.luminance() < dark.colors.surface_raised.luminance());
    }
}

#[cfg(all(test, feature = "kit"))]
mod tests {
    use super::*;

    #[test]
    fn from_kit_maps_brand_accent_and_keeps_contrast() {
        for dark in [false, true] {
            let kit = rune_kit_core::Kit::neutral(dark);
            let theme = Theme::from_kit(&kit);
            assert_eq!(theme.colors.accent, kit.c.bg_accent);
            assert!(theme.colors.text.contrast(theme.colors.surface) >= 4.4);
            assert!(theme.colors.text_on_accent.contrast(theme.colors.accent) >= 4.4);
        }
    }
}
