//! Content available to assistive technology only.

use rune::{El, el, text};
use rune_tokens::Typography;

/// Wraps `content` in a 1×1 clipped, transparent box so it stays in the accessibility tree
/// without taking visible space.
pub fn visually_hidden(content: El) -> El {
    el().key("sr").size(1.0, 1.0).opacity(0.0).clip_x().clip_y().child(content)
}

/// A screen-reader-only text node.
pub fn sr_only(label: impl Into<String>) -> El {
    visually_hidden(text(label.into()).font(Typography::default().ui))
}
