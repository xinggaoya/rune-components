//! Semantic colour roles and the palette generator behind [`crate::Theme::from_palette`].

use rune::Color;

/// The three seed colours a theme is generated from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaletteSeed {
    /// Page background; its luminance decides whether the theme is dark or light.
    pub bg: Color,
    /// Primary text colour.
    pub fg: Color,
    /// Brand / primary action colour.
    pub accent: Color,
}

/// Colours for one status role (success, warning, danger, info).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusPalette {
    /// Legible text and icons on `bg` or `surface`.
    pub fg: Color,
    /// Tinted surface for soft badges, alerts and callouts.
    pub bg: Color,
    /// Border matching the tinted surface.
    pub border: Color,
    /// Saturated fill for solid buttons and indicators.
    pub solid: Color,
    /// Text drawn on `solid`.
    pub on_solid: Color,
}

/// Semantic colour roles. Components read these instead of raw colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// Page / window background, behind all surfaces.
    pub canvas: Color,
    /// Default card, panel and control surface.
    pub surface: Color,
    /// Raised surface: secondary buttons, popovers, inputs.
    pub surface_raised: Color,
    /// Recessed surface: tracks, wells, grouped containers.
    pub surface_sunken: Color,
    /// Colour while hovering a neutral surface (solid replacement fill).
    pub surface_hover: Color,
    /// Colour while pressing a neutral surface.
    pub surface_active: Color,
    /// Disabled control fill.
    pub surface_disabled: Color,
    /// Floating panel surface (menus, dialogs, popovers).
    pub overlay: Color,
    /// Translucent hover overlay for tiles and list rows.
    pub hover: Color,
    /// Translucent pressed overlay.
    pub active: Color,
    /// Modal backdrop.
    pub scrim: Color,

    /// Primary text.
    pub text: Color,
    /// Secondary text and icons.
    pub text_muted: Color,
    /// Placeholder and tertiary text.
    pub text_subtle: Color,
    /// Disabled text.
    pub text_disabled: Color,
    /// Text on accent / solid fills.
    pub text_on_accent: Color,
    /// Accent-coloured text and links, legible on surfaces.
    pub text_accent: Color,

    /// Hairline borders and dividers.
    pub border_subtle: Color,
    /// Default control border.
    pub border: Color,
    /// Emphasised border (hover, checked, handles).
    pub border_strong: Color,
    /// Focus ring colour.
    pub border_focus: Color,
    /// Disabled border.
    pub border_disabled: Color,

    /// Brand accent fill.
    pub accent: Color,
    /// Accent fill while hovered.
    pub accent_hover: Color,
    /// Accent fill while pressed.
    pub accent_active: Color,
    /// Subtle accent tint (selected rows, soft buttons, badges).
    pub accent_soft: Color,
    /// Hover state of `accent_soft`.
    pub accent_soft_hover: Color,
    /// Text selection highlight.
    pub selection: Color,
    /// Unchecked switch / slider track.
    pub track: Color,
    /// Switch thumb and slider handle.
    pub knob: Color,

    pub success: StatusPalette,
    pub warning: StatusPalette,
    pub danger: StatusPalette,
    pub info: StatusPalette,
}

/// Semantic intent shared by badges, tags, alerts and callouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
    Info,
}

/// Resolved colours for a [`Tone`], adapted to the active theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToneColors {
    pub fg: Color,
    pub bg: Color,
    pub border: Color,
    pub solid: Color,
    pub on_solid: Color,
}

impl Palette {
    /// Resolves a semantic [`Tone`] against this palette.
    pub fn tone(&self, tone: Tone) -> ToneColors {
        match tone {
            Tone::Neutral => ToneColors {
                fg: self.text,
                bg: self.surface_sunken,
                border: self.border,
                solid: self.text_muted,
                on_solid: self.surface,
            },
            Tone::Accent => ToneColors {
                fg: self.text_accent,
                bg: self.accent_soft,
                border: self.accent_soft_hover,
                solid: self.accent,
                on_solid: self.text_on_accent,
            },
            Tone::Success => from_status(self.success),
            Tone::Warning => from_status(self.warning),
            Tone::Danger => from_status(self.danger),
            Tone::Info => from_status(self.info),
        }
    }

    /// Derives a full palette from three seed colours. `bg` luminance selects the dark or light
    /// derivation; text and status tones are lifted until they meet a readable contrast ratio.
    pub fn derive(seed: PaletteSeed) -> Palette {
        let dark = seed.bg.luminance() < 0.35;
        let bg = seed.bg;
        let fg = seed.fg;
        let toward = |t: f32| bg.mix(fg, t);

        let surface = if dark { toward(0.05) } else { bg.mix(Color::WHITE, 0.72) };
        let surface_raised = if dark { toward(0.09) } else { Color::WHITE };
        let surface_sunken = if dark { bg.mix(Color::BLACK, 0.22).mix(fg, 0.03) } else { toward(0.045) };
        let surface_hover = if dark { toward(0.12) } else { surface.mix(fg, 0.055) };
        let surface_active = if dark { toward(0.17) } else { surface.mix(fg, 0.09) };
        let surface_disabled = if dark { toward(0.06) } else { toward(0.05) };
        let overlay = if dark { toward(0.11) } else { Color::WHITE };
        let hover = if dark { Color::WHITE.alpha(0.07) } else { fg.alpha(0.055) };
        let active = if dark { Color::WHITE.alpha(0.11) } else { fg.alpha(0.09) };
        let scrim = Color::BLACK.alpha(if dark { 0.55 } else { 0.32 });

        let text = fg;
        // Muted and subtle text are lifted until they stay legible on elevated surfaces.
        let text_muted = readable_on(toward(if dark { 0.68 } else { 0.66 }), surface_raised, 4.75, dark);
        let text_subtle = readable_on(toward(if dark { 0.50 } else { 0.48 }), surface_raised, 3.75, dark);
        let text_disabled = toward(if dark { 0.40 } else { 0.38 });

        let border_subtle = toward(if dark { 0.08 } else { 0.07 });
        let border = toward(if dark { 0.15 } else { 0.14 });
        let border_strong = toward(if dark { 0.28 } else { 0.26 });
        let border_disabled = toward(0.09);

        let accent = seed.accent;
        let accent_hover = if dark { accent.mix(Color::WHITE, 0.14) } else { accent.mix(Color::BLACK, 0.10) };
        let accent_active = if dark { accent.mix(Color::BLACK, 0.14) } else { accent.mix(Color::BLACK, 0.20) };
        let accent_soft = surface.mix(accent, if dark { 0.18 } else { 0.12 });
        let accent_soft_hover = surface.mix(accent, if dark { 0.28 } else { 0.20 });
        let text_on_accent = on_color(accent);
        let text_accent = readable_on(accent, surface, 4.5, dark);
        let selection = accent.alpha(0.32);
        let track = toward(if dark { 0.22 } else { 0.18 });
        let knob = Color::WHITE;

        let status = |base: Color| status_palette(base, dark, surface);
        let success = status(Color::srgb(0x22c55e));
        let warning = status(Color::srgb(0xf59e0b));
        let danger = status(Color::srgb(0xef4444));
        let info = status(Color::srgb(0x3b82f6));

        Palette {
            canvas: bg,
            surface,
            surface_raised,
            surface_sunken,
            surface_hover,
            surface_active,
            surface_disabled,
            overlay,
            hover,
            active,
            scrim,
            text,
            text_muted,
            text_subtle,
            text_disabled,
            text_on_accent,
            text_accent,
            border_subtle,
            border,
            border_strong,
            border_focus: readable_on(accent, surface, 3.0, dark),
            border_disabled,
            accent,
            accent_hover,
            accent_active,
            accent_soft,
            accent_soft_hover,
            selection,
            track,
            knob,
            success,
            warning,
            danger,
            info,
        }
    }
}

fn from_status(s: StatusPalette) -> ToneColors {
    ToneColors { fg: s.fg, bg: s.bg, border: s.border, solid: s.solid, on_solid: s.on_solid }
}

fn status_palette(base: Color, dark: bool, surface: Color) -> StatusPalette {
    StatusPalette {
        fg: readable_on(base, surface, 4.5, dark),
        bg: surface.mix(base, if dark { 0.16 } else { 0.10 }),
        border: surface.mix(base, if dark { 0.38 } else { 0.30 }),
        solid: base,
        on_solid: on_color(base),
    }
}

/// Picks white or black ink for an arbitrary solid `fill`, whichever contrasts more.
pub fn readable_ink(fill: Color) -> Color {
    if fill.contrast(Color::WHITE) >= fill.contrast(Color::BLACK) { Color::WHITE } else { Color::BLACK }
}

/// Picks white or black ink for solid `fill`, whichever contrasts more.
pub(crate) fn on_color(fill: Color) -> Color {
    readable_ink(fill)
}

/// Returns `color` if it already reaches `min` contrast over `bg`; otherwise mixes it toward white
/// (on dark backgrounds) or black (on light backgrounds) just far enough to reach it.
fn readable_on(color: Color, bg: Color, min: f32, lighten: bool) -> Color {
    if color.contrast(bg) >= min {
        return color;
    }
    let target = if lighten { Color::WHITE } else { Color::BLACK };
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..20 {
        let mid = (lo + hi) * 0.5;
        if color.mix(target, mid).contrast(bg) >= min {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    color.mix(target, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed(bg: &str, fg: &str, accent: &str) -> PaletteSeed {
        PaletteSeed {
            bg: rune::hex(bg).unwrap(),
            fg: rune::hex(fg).unwrap(),
            accent: rune::hex(accent).unwrap(),
        }
    }

    #[test]
    fn dark_palette_keeps_text_readable() {
        let p = Palette::derive(seed("#0e1017", "#edeff8", "#6d5ef0"));
        // Elevated surfaces get lighter on dark backgrounds.
        assert!(p.canvas.luminance() < p.surface.luminance());
        assert!(p.surface.luminance() < p.surface_raised.luminance());
        assert!(p.text.contrast(p.surface) >= 7.0);
        assert!(p.text_muted.contrast(p.surface) >= 4.5);
        assert!(p.text_accent.contrast(p.surface) >= 4.4);
        for status in [p.success, p.warning, p.danger, p.info] {
            assert!(status.fg.contrast(p.surface) >= 4.4);
            assert!(status.on_solid.contrast(status.solid) >= 4.4);
        }
    }

    #[test]
    fn light_palette_keeps_text_readable() {
        let p = Palette::derive(seed("#f3f4f9", "#161925", "#5b53e8"));
        // Surfaces are lighter than the page on light backgrounds.
        assert!(p.canvas.luminance() < p.surface.luminance());
        assert!(p.text.contrast(p.surface) >= 7.0);
        assert!(p.text_muted.contrast(p.surface) >= 4.4);
        assert!(p.text_accent.contrast(p.surface) >= 4.4);
        for status in [p.success, p.warning, p.danger, p.info] {
            assert!(status.fg.contrast(p.surface) >= 4.4);
            assert!(status.on_solid.contrast(status.solid) >= 4.4);
        }
    }

    #[test]
    fn solid_ink_contrasts_with_fill() {
        let p = Palette::derive(seed("#0e1017", "#edeff8", "#fde047"));
        assert_eq!(p.text_on_accent, Color::BLACK);
    }
}
