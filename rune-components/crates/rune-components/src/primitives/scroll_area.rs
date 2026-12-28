//! Themed scroll viewport with optional edge fade and an overlay scroll bar.

use std::cell::Cell;
use std::rc::Rc;

use rune::{Drag, El, GridTrack, Live, Phase, ScrollPos, ScrollSpec, Tx, col, el, row};
use rune_headless::scroll_bar::thumb_geometry;
use rune_tokens::{Radius, Theme};

/// Scroll axis of a [`ScrollArea`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAxis {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

/// Gap between the overlay bar and the viewport edges, in points.
const BAR_INSET: f32 = 2.0;
/// Width of the overlay bar's track and hit strip, in points.
const BAR_HIT_WIDTH: f32 = 8.0;
/// Thickness of the painted thumb, in points.
const BAR_THUMB_WIDTH: f32 = 4.0;
/// Shortest thumb length, in points.
const BAR_MIN_THUMB: f32 = 28.0;
/// Opacity that keeps the hit strip interactive while painting nothing visible.
const BAR_HIT_OPACITY: f32 = 0.019;
/// Alpha of the thumb fill against the theme's muted text tone.
const BAR_THUMB_ALPHA: f32 = 0.55;

/// A scroll viewport over one child, with an overlay scroll bar on every axis it scrolls.
///
/// The viewport needs a bounded height (or width for horizontal scrolling): set one on the
/// parent or on the returned element with `.h(..)` / `.grow(1.0)` inside a bounded column.
/// The bar appears whenever the content overflows and can be dragged, or pressed to jump.
pub struct ScrollArea {
    axis: ScrollAxis,
    stick_bottom: bool,
    fade: f32,
    key: String,
    child: Option<El>,
}

impl ScrollArea {
    pub fn new(axis: ScrollAxis) -> Self {
        Self { axis, stick_bottom: false, fade: 0.0, key: "scroll-area".to_owned(), child: None }
    }

    pub fn vertical() -> Self {
        Self::new(ScrollAxis::Vertical)
    }

    pub fn horizontal() -> Self {
        Self::new(ScrollAxis::Horizontal)
    }

    pub fn both() -> Self {
        Self::new(ScrollAxis::Both)
    }

    /// Keep the bottom pinned to the end of the content while it grows (`ScrollSpec::stick_bottom`).
    pub fn stick_bottom(mut self, on: bool) -> Self {
        self.stick_bottom = on;
        self
    }

    /// Width in points of the content fade at the scrolling edges (`El::scroll_edge_fade`).
    pub fn edge_fade(mut self, width: f32) -> Self {
        self.fade = width.max(0.0);
        self
    }

    /// Element key of the scroll viewport (default `"scroll-area"`). The wrapper is keyed
    /// `{key}-area` and the bars `{key}-scrollbar` / `{key}-scrollbar-x`; give each scroll area on
    /// a page its own key when several can be scrolled independently.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        // Vertical viewports must be columns: a flex row stretches its single child to the
        // viewport height, which caps the content and stops the viewport from overflowing.
        let viewport = match self.axis {
            ScrollAxis::Vertical => col().key(self.key.clone()).scroll(ScrollSpec { stick_bottom: self.stick_bottom }),
            ScrollAxis::Horizontal => row().key(self.key.clone()).scroll_x(),
            ScrollAxis::Both => col().key(self.key.clone()).scroll_xy(),
        };
        let mut viewport = viewport;
        if self.fade > 0.0 {
            viewport = viewport.scroll_edge_fade(self.fade);
        }
        if let Some(child) = self.child {
            viewport = viewport.child(child);
        }
        with_scroll_bar(viewport, &self.key, self.axis, t)
    }
}

/// Wraps a scroll viewport in a single-cell grid shared with its overlay scroll bar(s).
///
/// The returned wrapper takes over the viewport's outer placement: callers size and place it
/// (`.w_full()`, `.h(..)`, `.max_h(..)`, `.grow(1.0)`, `.min_h(0.0)`) exactly as they sized the
/// viewport itself. `key` is the viewport's element key; the wrapper is keyed `{key}-area`, the
/// bars `{key}-scrollbar` / `{key}-scrollbar-x`.
///
/// The single `1fr` cell lets the wrapper work with every placement: with a definite height
/// (`.h(..)` or `.grow(1.0)` in a bounded parent) the viewport fills it; with only a `.max_h(..)`
/// cap it first takes the content height and is clamped to the cap, and the viewport shrinks to
/// scroll instead of overflowing.
pub(crate) fn with_scroll_bar(viewport: El, key: &str, axis: ScrollAxis, t: &Theme) -> El {
    let vertical = matches!(axis, ScrollAxis::Vertical | ScrollAxis::Both);
    let horizontal = matches!(axis, ScrollAxis::Horizontal | ScrollAxis::Both);

    // Latest scroll position of the viewport, shared with the drag handlers.
    let pos = Rc::new(Cell::new(ScrollPos::default()));
    let shared = pos.clone();
    let mut viewport = viewport
        .w_full()
        .min_w(0.0)
        .min_h(0.0)
        // `on_scroll_offset` handlers run before the frame draws and `Live` writes show in the
        // same frame, so the thumb follows the scroll without a view commit.
        .chain_scroll_offset(move |at| shared.set(at));

    let mut bars: Vec<El> = Vec::new();
    if vertical {
        let (track, strip, observer) = build_bar(key, true, pos.clone(), t);
        viewport = viewport.chain_scroll_offset(observer);
        bars.push(track);
        bars.push(strip);
    }
    if horizontal {
        let (track, strip, observer) = build_bar(key, false, pos, t);
        viewport = viewport.chain_scroll_offset(observer);
        bars.push(track);
        bars.push(strip);
    }

    let mut outer = el()
        .key(format!("{key}-area"))
        .w_full()
        .min_w(0.0)
        .min_h(0.0)
        .grid_columns(&[GridTrack::fr(1.0)])
        .grid_rows(&[GridTrack::fr(1.0)])
        .child(viewport);
    for bar in bars {
        outer = outer.child(bar);
    }
    outer
}

/// Builds one overlay bar: the painted track with its live thumb, the invisible hit strip that
/// takes presses and wheel events, and the scroll-offset observer driving both.
fn build_bar(key: &str, vertical: bool, pos: Rc<Cell<ScrollPos>>, t: &Theme) -> (El, El, impl Fn(ScrollPos) + 'static) {
    let bar_key = format!("{key}-{}", if vertical { "scrollbar" } else { "scrollbar-x" });
    let thumb: Live<[f32; 4]> = Live::new([0.0; 4]);
    let opacity: Live<f32> = Live::new(0.0);
    let hit: Live<f32> = Live::new(0.0);

    let mut track = el().key(&bar_key);
    let mut strip = el().key(format!("{bar_key}-hit"));
    if vertical {
        track = track.pin(None, Some(BAR_INSET), Some(BAR_INSET), Some(BAR_INSET)).w(BAR_HIT_WIDTH);
        strip = strip.pin(None, Some(BAR_INSET), Some(BAR_INSET), Some(BAR_INSET)).w(BAR_HIT_WIDTH);
    } else {
        track = track.pin(Some(BAR_INSET), None, Some(BAR_INSET), Some(BAR_INSET)).h(BAR_HIT_WIDTH);
        strip = strip.pin(Some(BAR_INSET), None, Some(BAR_INSET), Some(BAR_INSET)).h(BAR_HIT_WIDTH);
    }
    track = track.a11y_hidden().live_opacity(&opacity).child(
        el().key(format!("{bar_key}-thumb"))
            .absolute(0.0, 0.0)
            .live_rect(&thumb)
            .radius(Radius::FULL)
            .fill(t.colors.text_muted.alpha(BAR_THUMB_ALPHA)),
    );

    let drag_key = key.to_owned();
    let drag_pos = pos;
    let strip = strip
        .live_opacity(&hit)
        .wheel_scrolls(key)
        .on_drag_any(move |d, tx| drag_bar(vertical, &drag_key, &drag_pos, d, tx));

    let obs_thumb = thumb;
    let obs_opacity = opacity;
    let obs_hit = hit;
    let observer = move |at: ScrollPos| {
        let axis = usize::from(vertical);
        let shown = at.drawn[axis].max(0.0);
        let max = at.max[axis].max(0.0);
        let offset = at.offset[axis].max(0.0);
        let track_len = (shown - 2.0 * BAR_INSET).max(0.0);
        if max > 0.5 && track_len >= BAR_MIN_THUMB {
            let g = thumb_geometry(shown, max, offset, track_len, BAR_MIN_THUMB, 0.0);
            let pad = (BAR_HIT_WIDTH - BAR_THUMB_WIDTH) * 0.5;
            let rect = if vertical {
                [pad, g.offset, BAR_THUMB_WIDTH, g.length]
            } else {
                [g.offset, pad, g.length, BAR_THUMB_WIDTH]
            };
            obs_thumb.set(rect);
            obs_opacity.set(1.0);
            obs_hit.set(BAR_HIT_OPACITY);
        } else {
            obs_opacity.set(0.0);
            obs_hit.set(0.0);
        }
    };
    (track, strip, observer)
}

/// Handles a press or drag on an overlay bar's hit strip: pressing the thumb drags it from the
/// caught point, pressing the track jumps so the thumb centres on the pointer, and moving maps
/// the thumb's leading edge back to a scroll offset for the viewport keyed `key`.
fn drag_bar(vertical: bool, key: &str, pos: &Rc<Cell<ScrollPos>>, d: &mut Drag, tx: &mut Tx) {
    let at = pos.get();
    let axis = usize::from(vertical);
    let shown = at.drawn[axis].max(0.0);
    let max = at.max[axis].max(0.0);
    let offset = at.offset[axis].max(0.0);
    // The hit strip spans the track, so its own size is the track length.
    let track_len = (if vertical { d.h } else { d.w }).max(0.0);
    if max <= 0.5 || track_len < BAR_MIN_THUMB {
        return;
    }
    let g = thumb_geometry(shown, max, offset, track_len, BAR_MIN_THUMB, 0.0);
    let travel = (track_len - g.length).max(0.0);
    let along = if vertical { d.y } else { d.x };
    let mut target: Option<f32> = None;
    match d.phase {
        Phase::Down => {
            if g.contains(along) {
                d.data = along - g.offset;
            } else {
                let grab = g.length * 0.5;
                d.data = grab;
                if travel > 0.0 {
                    let top = (along - grab).clamp(0.0, travel);
                    target = Some((top / travel) * max);
                }
            }
        }
        Phase::Move => {
            if travel > 0.0 {
                let top = (along - d.data).clamp(0.0, travel);
                target = Some((top / travel) * max);
            }
        }
        Phase::Up => {}
    }
    if let Some(target) = target {
        let target = target.clamp(0.0, max);
        if vertical {
            tx.scroll_to_instant(key, at.offset[0], target);
        } else {
            tx.scroll_to_instant(key, target, at.offset[1]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn view(content_height: &usize, _: &mut Cx<usize>) -> El {
        let t = Theme::dark();
        col().key("root").w(300.0).h(200.0).child(
            ScrollArea::vertical()
                .key("list")
                .child(col().key("content").w_full().h(*content_height as f32))
                .build(&t)
                .w_full()
                .grow(1.0)
                .min_h(0.0),
        )
    }

    #[test]
    fn overlay_scroll_bar_hides_without_overflow_and_drags_to_the_end() {
        let mut rt = Runtime::new(120usize, view, (300.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let (_, hidden) = rt.presented("list-scrollbar").expect("track exists");
        assert!(hidden < 0.01, "no bar while the content fits: {hidden}");

        rt.update(|h, _| *h = 1000);
        rt.frame(2.0 / 60.0);
        rt.frame(3.0 / 60.0);
        let (track, opacity) = rt.presented("list-scrollbar").expect("track");
        let (thumb, _) = rt.presented("list-scrollbar-thumb").expect("thumb");
        assert!(opacity > 0.99, "bar shows once the content overflows: {opacity}");
        assert!((track[0] - (300.0 - BAR_INSET - BAR_HIT_WIDTH)).abs() < 0.6, "track on the right edge: {track:?}");
        assert!((track[1] - BAR_INSET).abs() < 0.6, "track starts at the top inset: {track:?}");
        assert!((track[3] - (200.0 - 2.0 * BAR_INSET)).abs() < 0.6, "track spans the viewport: {track:?}");
        let g = thumb_geometry(200.0, 800.0, 0.0, 200.0 - 2.0 * BAR_INSET, BAR_MIN_THUMB, 0.0);
        assert!((thumb[1] - (BAR_INSET + g.offset)).abs() < 0.6, "thumb starts at the top: {thumb:?}");
        assert!((thumb[3] - g.length).abs() < 0.6, "thumb length follows the overflow ratio: {thumb:?}");

        // Drag the thumb from its caught point to the bottom of the track.
        let x = track[0] + BAR_HIT_WIDTH * 0.5;
        let y = thumb[1] + thumb[3] * 0.5;
        rt.pointer_move(x, y);
        rt.frame(4.0 / 60.0);
        rt.pointer_down(x, y);
        rt.pointer_move(x, track[1] + track[3] - 1.0);
        rt.frame(5.0 / 60.0);
        rt.pointer_up(x, track[1] + track[3] - 1.0);
        rt.frame(6.0 / 60.0);
        let (content, _) = rt.presented("content").expect("content");
        assert!((content[1] + 800.0).abs() < 1.0, "thumb dragged to the end shows the content's end: {content:?}");
        let (thumb_end, _) = rt.presented("list-scrollbar-thumb").expect("thumb");
        assert!(thumb_end[1] > thumb[1] + 100.0, "thumb follows the drag: {thumb:?} -> {thumb_end:?}");

        // Press the track above the thumb to jump back toward the start.
        rt.pointer_move(x, track[1] + 6.0);
        rt.pointer_down(x, track[1] + 6.0);
        rt.pointer_up(x, track[1] + 6.0);
        rt.frame(7.0 / 60.0);
        rt.frame(8.0 / 60.0);
        let (content_top, _) = rt.presented("content").expect("content");
        assert!(content_top[1] > -10.0, "track press at the top jumps back: {content_top:?}");
    }

    fn view_x(content_width: &usize, _: &mut Cx<usize>) -> El {
        let t = Theme::dark();
        row().key("root").w(300.0).h(120.0).child(
            ScrollArea::horizontal()
                .key("strip")
                .child(row().key("content").h_full().w(*content_width as f32))
                .build(&t)
                .w_full()
                .grow(1.0)
                .min_w(0.0),
        )
    }

    #[test]
    fn horizontal_scroll_bar_drags_sideways() {
        let mut rt = Runtime::new(1000usize, view_x, (300.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let (track, opacity) = rt.presented("strip-scrollbar-x").expect("horizontal track");
        let (thumb, _) = rt.presented("strip-scrollbar-x-thumb").expect("horizontal thumb");
        assert!(opacity > 0.99, "horizontal bar shows on overflow: {opacity}");
        assert!((track[0] - BAR_INSET).abs() < 0.6, "track starts at the left inset: {track:?}");
        assert!((track[2] - (300.0 - 2.0 * BAR_INSET)).abs() < 0.6, "track spans the viewport width: {track:?}");
        assert!((track[1] - (120.0 - BAR_INSET - BAR_HIT_WIDTH)).abs() < 0.6, "track sits on the bottom edge: {track:?}");
        let g = thumb_geometry(300.0, 700.0, 0.0, 300.0 - 2.0 * BAR_INSET, BAR_MIN_THUMB, 0.0);
        assert!((thumb[0] - (BAR_INSET + g.offset)).abs() < 0.6, "thumb starts at the left: {thumb:?}");
        assert!((thumb[2] - g.length).abs() < 0.6, "thumb width follows the overflow ratio: {thumb:?}");

        let x = thumb[0] + thumb[2] * 0.5;
        let y = track[1] + BAR_HIT_WIDTH * 0.5;
        rt.pointer_move(x, y);
        rt.frame(2.0 / 60.0);
        rt.pointer_down(x, y);
        rt.pointer_move(track[0] + track[2] - 1.0, y);
        rt.frame(3.0 / 60.0);
        rt.pointer_up(track[0] + track[2] - 1.0, y);
        rt.frame(4.0 / 60.0);
        let (content, _) = rt.presented("content").expect("content");
        assert!((content[0] + 700.0).abs() < 1.0, "thumb dragged to the end shows the content's end: {content:?}");
    }
}
