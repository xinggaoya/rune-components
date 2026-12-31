//! Shared internal helpers used across components. Not part of the public API.

use std::time::Duration;

use rune::{Anim, Color, Curve, Easing, El, GridTrack, Icon, Live, LoopSpec, Tx, TxHandler, el, icon, row};
use rune_headless::Acts;
use rune_tokens::{ControlSize, Theme};

/// A square, centred, accessibility-hidden glyph.
pub(crate) fn glyph(glyph: &'static Icon, size: f32, color: Color) -> El {
    el().size(size, size).center().a11y_hidden().child(icon(glyph, size).color(color))
}

/// Loading spinner glyph, rotating on the shared render clock.
pub(crate) fn spinner(size: f32, color: Color) -> El {
    glyph(&rune_icons::LOADER, size, color).looping(LoopSpec::rotation(0.85).essential(true))
}

/// Hover state layers (fills, borders, brightness) land immediately so sweeping across rows
/// never feels laggy, then fade out quickly to avoid leaving a trail of highlighted items.
pub(crate) fn hover_motion(el: El) -> El {
    el.hover_motion(Anim::INSTANT, Curve::tween(0.05, Easing::EASE_OUT))
}

/// Applies [`hover_motion`] as the default hover curves for every hover track in `el`'s subtree.
pub(crate) fn hover_motion_within(el: El) -> El {
    el.hover_motion_within(Anim::INSTANT, Curve::tween(0.05, Easing::EASE_OUT))
}

/// Horizontal hairline divider.
pub(crate) fn hairline(t: &Theme) -> El {
    el().w_full().h(1.0).fill(t.colors.border_subtle)
}

/// Standard gap between an icon and its label at .
pub(crate) fn icon_gap(size: ControlSize) -> f32 {
    match size {
        ControlSize::Mini | ControlSize::Small => 5.0,
        ControlSize::Regular => 6.0,
        ControlSize::Large | ControlSize::ExtraLarge => 8.0,
    }
}

/// How long a copy confirmation (icon cross-fade and tooltip) stays visible.
pub(crate) const COPIED_HOLD: Duration = Duration::from_millis(1400);

/// Replaces `{name}` placeholders in a [`rune_tokens::Labels`] template.
pub(crate) fn fill_template(template: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = template.to_owned();
    for (token, value) in pairs {
        out = out.replace(token, value);
    }
    out
}

/// Icon button that copies `text` to the clipboard and cross-fades to a check mark for a moment.
/// `extra` runs after the copy (for example to raise a toast).
pub(crate) fn copy_button(
    t: &Theme,
    text: String,
    label: String,
    side: f32,
    glyph_size: f32,
    extra: Option<TxHandler>,
) -> El {
    let c = &t.colors;
    let copy_icon = Live::<f32>::new(1.0);
    let check_icon = Live::<f32>::new(0.0);
    let anim = Curve::tween(0.12, Easing::EASE_OUT);
    let copy_bind = copy_icon.smooth_with(anim);
    let check_bind = check_icon.smooth_with(anim);
    let (copy_live, check_live) = (copy_icon.clone(), check_icon.clone());

    let mut acts = Acts::new();
    acts.press_tx_any(move |tx: &mut Tx| {
        tx.copy(text.clone());
        copy_live.pulse(0.0, 1.0, COPIED_HOLD);
        check_live.pulse(1.0, 0.0, COPIED_HOLD);
    });

    let visual = el()
        .size(side, side)
        .grid_columns(&[GridTrack::fixed(side)])
        .child(
            el()
                .grid_place(0, 1, 0, 1)
                .center()
                .live_opacity(copy_bind)
                .child(glyph(&rune_icons::COPY, glyph_size, c.text_muted)),
        )
        .child(
            el()
                .grid_place(0, 1, 0, 1)
                .center()
                .live_opacity(check_bind)
                .child(glyph(&rune_icons::CHECK, glyph_size, c.success.fg)),
        );
    let button = row()
        .role("button")
        .label(label)
        .size(side, side)
        .center()
        .radius(t.radius.sm)
        .hover_fill(c.surface_hover)
        .press_fill(c.surface_active)
        .child(visual);
    let button = hover_motion(button);
    let el = acts.apply(button.focusable(true).press_on_return(), true);
    match extra {
        Some(extra) => el.chain_on_press(extra),
        None => el,
    }
}

/// Lowercase key fragment from arbitrary text (`"Product design"` -> `"product-design"`).
/// Non-ASCII letters are kept, and symbol-only input falls back to a deterministic hash so
/// distinct labels never collapse to the same empty slug.
pub(crate) fn key_slug(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() && !s.is_empty() {
        let mut hash: u32 = 0x811c_9dc5;
        for byte in s.as_bytes() {
            hash ^= *byte as u32;
            hash = hash.wrapping_mul(0x0100_0193);
        }
        return format!("{hash:08x}");
    }
    trimmed.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_highlight_lands_immediately_and_fades_quickly() {
        let (enter, exit) = hover_motion(el())
            .hover_motion_curves()
            .expect("hover curves on element");
        assert!(enter.is_instant(), "hover highlight must appear without delay: {enter:?}");
        assert!(
            exit.curve.logical_duration() <= 0.06,
            "hover exit should fade fast to avoid trailing highlights: {exit:?}"
        );

        let (enter, exit) = hover_motion_within(el())
            .hover_within_curves()
            .expect("subtree hover curves");
        assert!(enter.is_instant(), "subtree hover highlight must appear without delay: {enter:?}");
        assert!(exit.curve.logical_duration() <= 0.06);
    }

    #[test]
    fn key_slug_keeps_ascii_and_distinguishes_unicode_labels() {
        assert_eq!(key_slug("Product design"), "product-design");
        assert_eq!(key_slug("设计"), "设计");
        assert_ne!(key_slug("设计"), key_slug("研发"));
        assert_ne!(key_slug("!!!"), key_slug("???"));
    }
}
