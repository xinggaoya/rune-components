//! Themed scroll viewport with optional edge fade and an overlay scroll bar.

use std::cell::Cell;
use std::rc::Rc;

use rune::{Curve, Drag, Easing, El, GridTrack, Live, Phase, ScrollPos, ScrollSpec, StateAccess, Tx, col, el, row};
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
/// Alpha of the wider highlight shown while the bar is hovered or dragged.
const BAR_WIDE_ALPHA: f32 = 0.85;

type ScrollCallback = Rc<dyn Fn(StateAccess<'_>, ScrollPos, &mut Tx)>;

/// A scroll viewport over one child, with an overlay scroll bar on every axis it scrolls.
///
/// The viewport needs a bounded height (or width for horizontal scrolling): set one on the
/// parent or on the returned element with `.h(..)` / `.grow(1.0)` inside a bounded column.
/// The bar appears whenever the content overflows: hovering or dragging widens and brightens
/// the thumb, dragging scrolls, and pressing the track jumps to the pointer.
pub struct ScrollArea {
    axis: ScrollAxis,
    stick_bottom: bool,
    fade: f32,
    key: String,
    child: Option<El>,
    on_scroll: Option<ScrollCallback>,
}

impl ScrollArea {
    pub fn new(axis: ScrollAxis) -> Self {
        Self { axis, stick_bottom: false, fade: 0.0, key: "scroll-area".to_owned(), child: None, on_scroll: None }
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

    /// Called with the viewport's scroll position on first layout and whenever scrolling or a
    /// resize moves it. Mutations commit the view (for example to reveal a `BackTop` once past a
    /// threshold) unless the closure calls `Tx::live_only()`. Coexists with the overlay bar.
    pub fn on_scroll<S: 'static>(mut self, f: impl Fn(&mut S, ScrollPos, &mut Tx) + 'static) -> Self {
        self.on_scroll = Some(Rc::new(move |sa, pos, tx| f(sa.downcast::<S>(), pos, tx)));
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
        if let Some(handler) = self.on_scroll {
            viewport = viewport.on_scroll_offset_handler(move |sa, pos, tx| handler(sa, pos, tx));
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

/// Hover and drag state shared by a bar's hit strip and its drag handler: hovering or dragging
/// widens the thumb into the highlight pill, animated through `active`.
#[derive(Clone)]
struct BarActivation {
    hovering: Rc<Cell<bool>>,
    dragging: Rc<Cell<bool>>,
    active: Live<f32>,
}

impl BarActivation {
    fn new() -> Self {
        Self { hovering: Rc::new(Cell::new(false)), dragging: Rc::new(Cell::new(false)), active: Live::new(0.0) }
    }

    fn sync(&self) {
        self.active.set(if self.hovering.get() || self.dragging.get() { 1.0 } else { 0.0 });
    }

    fn set_hover(&self, inside: bool) {
        self.hovering.set(inside);
        self.sync();
    }

    fn set_dragging(&self, on: bool) {
        self.dragging.set(on);
        self.sync();
    }
}

/// Builds one overlay bar: the painted track with its live thumb and hover highlight, the
/// invisible hit strip that takes presses and wheel events, and the scroll-offset observer
/// driving both.
fn build_bar(key: &str, vertical: bool, pos: Rc<Cell<ScrollPos>>, t: &Theme) -> (El, El, impl Fn(ScrollPos) + 'static) {
    let bar_key = format!("{key}-{}", if vertical { "scrollbar" } else { "scrollbar-x" });
    let thumb: Live<[f32; 4]> = Live::new([0.0; 4]);
    let wide: Live<[f32; 4]> = Live::new([0.0; 4]);
    let opacity: Live<f32> = Live::new(0.0);
    let hit: Live<f32> = Live::new(0.0);
    let activation = BarActivation::new();
    let curve = Curve::tween(0.14, Easing::EASE_OUT);
    let active = activation.active.smooth_with(curve).rest_with(curve);

    let mut track = el().key(&bar_key);
    let mut strip = el().key(format!("{bar_key}-hit"));
    if vertical {
        track = track.pin(None, Some(BAR_INSET), Some(BAR_INSET), Some(BAR_INSET)).w(BAR_HIT_WIDTH);
        strip = strip.pin(None, Some(BAR_INSET), Some(BAR_INSET), Some(BAR_INSET)).w(BAR_HIT_WIDTH);
    } else {
        track = track.pin(Some(BAR_INSET), None, Some(BAR_INSET), Some(BAR_INSET)).h(BAR_HIT_WIDTH);
        strip = strip.pin(Some(BAR_INSET), None, Some(BAR_INSET), Some(BAR_INSET)).h(BAR_HIT_WIDTH);
    }
    track = track
        .a11y_hidden()
        .live_opacity(&opacity)
        .child(
            el().key(format!("{bar_key}-thumb-wide"))
                .absolute(0.0, 0.0)
                .live_rect(&wide)
                .radius(Radius::FULL)
                .fill(t.colors.text_muted.alpha(BAR_WIDE_ALPHA))
                .live_opacity(active),
        )
        .child(
            el().key(format!("{bar_key}-thumb"))
                .absolute(0.0, 0.0)
                .live_rect(&thumb)
                .radius(Radius::FULL)
                .fill(t.colors.text_muted.alpha(BAR_THUMB_ALPHA)),
        );

    let drag_key = key.to_owned();
    let drag_pos = pos;
    let press_activation = activation.clone();
    let hover_activation = activation;
    let strip = strip
        .live_opacity(&hit)
        .wheel_scrolls(key)
        .on_hover_change_any(move |inside, tx| {
            hover_activation.set_hover(inside);
            tx.live_only();
        })
        .on_pressing_change_any(move |pressing, tx| {
            press_activation.set_dragging(pressing);
            tx.live_only();
        })
        .on_drag_any(move |d, tx| drag_bar(vertical, &drag_key, &drag_pos, d, tx));

    let obs_thumb = thumb;
    let obs_wide = wide;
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
            let (rect, wide_rect) = if vertical {
                ([pad, g.offset, BAR_THUMB_WIDTH, g.length], [0.0, g.offset, BAR_HIT_WIDTH, g.length])
            } else {
                ([g.offset, pad, g.length, BAR_THUMB_WIDTH], [g.offset, 0.0, g.length, BAR_HIT_WIDTH])
            };
            obs_thumb.set(rect);
            obs_wide.set(wide_rect);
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
    // Dragging and its highlight feedback are live-only: no view rebuild per pointer move.
    tx.live_only();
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
        Phase::Up => {
            tx.live_only();
        }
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

    fn run_frames(rt: &mut Runtime<usize>, t: &mut f64, n: usize) {
        for _ in 0..n {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    #[test]
    fn overlay_scroll_bar_hides_without_overflow_and_drags_to_the_end() {
        let mut rt = Runtime::new(120usize, view, (300.0, 200.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        let mut t = 0.0;
        run_frames(&mut rt, &mut t, 2);
        let (_, hidden) = rt.presented("list-scrollbar").expect("track exists");
        assert!(hidden < 0.01, "no bar while the content fits: {hidden}");

        rt.update(|h, _| *h = 1000);
        run_frames(&mut rt, &mut t, 2);
        let (track, opacity) = rt.presented("list-scrollbar").expect("track");
        let (thumb, _) = rt.presented("list-scrollbar-thumb").expect("thumb");
        assert!(opacity > 0.99, "bar shows once the content overflows: {opacity}");
        assert!((track[0] - (300.0 - BAR_INSET - BAR_HIT_WIDTH)).abs() < 0.6, "track on the right edge: {track:?}");
        assert!((track[1] - BAR_INSET).abs() < 0.6, "track starts at the top inset: {track:?}");
        assert!((track[3] - (200.0 - 2.0 * BAR_INSET)).abs() < 0.6, "track spans the viewport: {track:?}");
        let g = thumb_geometry(200.0, 800.0, 0.0, 200.0 - 2.0 * BAR_INSET, BAR_MIN_THUMB, 0.0);
        assert!((thumb[1] - (BAR_INSET + g.offset)).abs() < 0.6, "thumb starts at the top: {thumb:?}");
        assert!((thumb[3] - g.length).abs() < 0.6, "thumb length follows the overflow ratio: {thumb:?}");
        let x = track[0] + BAR_HIT_WIDTH * 0.5;
        let (_, idle) = rt.presented("list-scrollbar-thumb-wide").expect("highlight pill");
        assert!(idle < 0.05, "highlight stays hidden at rest: {idle}");

        // Hovering eases the wide highlight in; leaving eases it back out.
        rt.pointer_move(x, 100.0);
        run_frames(&mut rt, &mut t, 14);
        let (_, hovered) = rt.presented("list-scrollbar-thumb-wide").expect("highlight pill");
        assert!(hovered > 0.9, "hovering widens and brightens the bar: {hovered}");
        rt.pointer_move(20.0, 100.0);
        run_frames(&mut rt, &mut t, 16);
        let (_, left) = rt.presented("list-scrollbar-thumb-wide").expect("highlight pill");
        assert!(left < 0.05, "leaving fades the highlight out: {left}");

        // Drag the thumb from its caught point to the bottom of the track.
        let y = thumb[1] + thumb[3] * 0.5;
        rt.pointer_move(x, 100.0);
        run_frames(&mut rt, &mut t, 10);
        rt.pointer_move(x, y);
        run_frames(&mut rt, &mut t, 10);
        let (_, rehover) = rt.presented("list-scrollbar-thumb-wide").expect("highlight pill");
        assert!(rehover > 0.8, "hovering again brings the highlight back: {rehover}");
        rt.pointer_down(x, y);
        run_frames(&mut rt, &mut t, 4);
        let (_, pressing) = rt.presented("list-scrollbar-thumb-wide").expect("highlight pill");
        assert!(pressing > 0.8, "pressing keeps the wide highlight up: {pressing}");
        rt.pointer_move(x, track[1] + track[3] - 1.0);
        run_frames(&mut rt, &mut t, 2);
        rt.pointer_up(x, track[1] + track[3] - 1.0);
        run_frames(&mut rt, &mut t, 2);
        let (content, _) = rt.presented("content").expect("content");
        assert!((content[1] + 800.0).abs() < 1.0, "thumb dragged to the end shows the content's end: {content:?}");
        let (thumb_end, _) = rt.presented("list-scrollbar-thumb").expect("thumb");
        assert!(thumb_end[1] > thumb[1] + 100.0, "thumb follows the drag: {thumb:?} -> {thumb_end:?}");

        // Press the track above the thumb to jump back toward the start.
        rt.pointer_move(x, track[1] + 6.0);
        rt.pointer_down(x, track[1] + 6.0);
        rt.pointer_up(x, track[1] + 6.0);
        run_frames(&mut rt, &mut t, 2);
        let (content_top, _) = rt.presented("content").expect("content");
        assert!(content_top[1] > -10.0, "track press at the top jumps back: {content_top:?}");
    }

    struct ScrollProbe {
        seen: f32,
        changed: usize,
    }

    fn probe_view(_s: &ScrollProbe, _: &mut Cx<ScrollProbe>) -> El {
        let t = Theme::dark();
        col().key("root").w(300.0).h(200.0).child(
            ScrollArea::vertical()
                .key("probe")
                .child(col().key("content").w_full().h(1000.0))
                .on_scroll(|s: &mut ScrollProbe, pos, tx| {
                    if pos.offset[1] > 100.0 && s.changed == 0 {
                        s.seen = pos.offset[1];
                        s.changed = 1;
                    } else {
                        tx.live_only();
                    }
                })
                .build(&t)
                .w_full()
                .grow(1.0)
                .min_h(0.0),
        )
    }

    #[test]
    fn on_scroll_observes_the_offset_and_commits_when_a_threshold_is_crossed() {
        let mut rt = Runtime::new(ScrollProbe { seen: 0.0, changed: 0 }, probe_view, (300.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.changed, 0, "no threshold crossed at rest");
        rt.wheel(150.0, 100.0, -120.0);
        for i in 1..=40 {
            rt.frame(0.05 + i as f64 / 60.0);
        }
        assert_eq!(rt.state.changed, 1, "crossing the threshold commits once");
        assert!(rt.state.seen > 100.0, "the callback sees the scrolled offset: {}", rt.state.seen);
        assert!(rt.live_only_warnings().is_empty(), "{:#?}", rt.live_only_warnings());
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
