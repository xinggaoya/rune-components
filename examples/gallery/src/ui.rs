//! Shared layout helpers for gallery pages.

use rune::{Color, El, col, row, text};
use rune_components::Theme;

/// A gallery page: display title, subtitle and stacked panels.
pub fn page(t: &Theme, title: &str, subtitle: &str, children: Vec<El>) -> El {
    col()
        .key("page")
        .w_full()
        .gap(20.0)
        .child(
            col()
                .gap(4.0)
                .child(text(title.to_owned()).font(t.typography.display).color(t.colors.text))
                .child(text(subtitle.to_owned()).font(t.typography.body).color(t.colors.text_muted)),
        )
        .children(children)
}

/// A bordered surface panel with a section heading.
pub fn panel(t: &Theme, title: &str, children: Vec<El>) -> El {
    col()
        .key(format!("panel-{}", slug(title)))
        .w_full()
        .gap(14.0)
        .padding(20.0)
        .radius(t.radius.xl)
        .fill(t.colors.surface)
        .border(1.0, t.colors.border_subtle)
        .child(text(title.to_owned()).font(t.typography.subheading).color(t.colors.text))
        .children(children)
}

/// A compact labelled sample wrapper.
pub fn sample(t: &Theme, label: &str, child: El) -> El {
    col().gap(6.0).items_start().child(text(label.to_owned()).font(t.typography.caption).color(t.colors.text_subtle)).child(child)
}

/// Two equal-width columns that stack onto separate rows when their content no longer fits the
/// available width side by side.
pub fn columns(left: El, right: El) -> El {
    row().w_full().gap(16.0).items_start().flex_wrap().child(left.grow(1.0)).child(right.grow(1.0))
}

pub fn slug(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

/// `#rrggbb` form of an opaque colour, for swatch captions.
pub fn hex6(c: Color) -> String {
    c.hex().chars().take(7).collect()
}

/// Small muted caption.
pub fn caption(t: &Theme, s: impl Into<String>) -> El {
    text(s.into()).font(t.typography.small).color(t.colors.text_muted)
}
