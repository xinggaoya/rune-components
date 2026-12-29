
use super::*;

/// A clip placed on a [`TimelineEditor`] track (`start` and `duration` in seconds).
#[derive(Clone, Debug)]
pub struct TimelineClip {
    pub(super) id: String,
    pub(super) track: usize,
    pub(super) start: f32,
    pub(super) duration: f32,
    pub(super) label: String,
    pub(super) tone: Tone,
}

impl TimelineClip {
    pub fn new(id: impl Into<String>, track: usize, start: f32, duration: f32, label: impl Into<String>) -> Self {
        Self { id: id.into(), track, start, duration: duration.max(0.1), label: label.into(), tone: Tone::Accent }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

pub(super) type ClipFn = Rc<dyn Fn(&str) -> TxHandler>;

/// Video/audio timeline editor: time ruler, stacked tracks, clips and a playhead.
///
/// ```ignore
/// TimelineEditor::new("timeline", &s.clips, 60.0)
///     .tracks(["Video", "Audio"])
///     .playhead(s.playhead)
///     .on_seek(|s: &mut App, secs, _: &mut Tx| s.playhead = secs)
///     .on_clip(|s: &mut App, id, _: &mut Tx| s.select_clip(id))
///     .build(&theme)
/// ```
pub struct TimelineEditor<'a> {
    pub(super) key: String,
    pub(super) clips: &'a [TimelineClip],
    pub(super) duration: f32,
    pub(super) playhead: f32,
    pub(super) tracks: Vec<String>,
    pub(super) px_per_sec: f32,
    pub(super) track_height: f32,
    pub(super) on_seek: Option<Rc<dyn Fn(f32) -> TxHandler>>,
    pub(super) on_clip: Option<ClipFn>,
}

impl<'a> TimelineEditor<'a> {
    pub fn new(key: impl Into<String>, clips: &'a [TimelineClip], duration: f32) -> Self {
        let track_count = clips.iter().map(|c| c.track + 1).max().unwrap_or(1).max(2);
        Self {
            key: key.into(),
            clips,
            duration: duration.max(1.0),
            playhead: 0.0,
            tracks: (0..track_count).map(|i| format!("Track {}", i + 1)).collect(),
            px_per_sec: 14.0,
            track_height: 40.0,
            on_seek: None,
            on_clip: None,
        }
    }

    pub fn tracks(mut self, tracks: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tracks = tracks.into_iter().map(Into::into).collect();
        self
    }

    /// Playhead position in seconds.
    pub fn playhead(mut self, playhead: f32) -> Self {
        self.playhead = playhead.clamp(0.0, self.duration);
        self
    }

    /// Horizontal zoom in points per second (default 14).
    pub fn zoom(mut self, px_per_sec: f32) -> Self {
        self.px_per_sec = px_per_sec.clamp(4.0, 80.0);
        self
    }

    /// Called with the clicked or dragged time in seconds on the ruler (click or drag to scrub).
    pub fn on_seek<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_seek = Some(Rc::new(move |secs: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, secs, tx))
        }));
        self
    }

    pub fn on_clip<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_clip = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let width = self.duration * self.px_per_sec;
        let label_w = 96.0;
        // Ruler.
        let mut ruler = row().key("ruler").w(width).h(24.0).items_center();
        let step = if self.px_per_sec >= 24.0 { 1.0 } else if self.px_per_sec >= 10.0 { 2.0 } else { 5.0 };
        let mut secs = 0.0f32;
        let mut ticks = row().gap(0.0);
        let mut count = 0usize;
        while secs <= self.duration {
            ticks = ticks.child(
                el()
                    .w(self.px_per_sec * step)
                    .h(24.0)
                    .items_center()
                    .pl(3.0)
                    .border_sides([0.0, 0.0, 0.0, 1.0], c.border_subtle)
                    .child(text(format!("{:.0}s", secs)).font(t.typography.caption).color(c.text_subtle)),
            );
            secs += step;
            count += 1;
            if count > 600 {
                break;
            }
        }
        ruler = ruler.child(ticks);
        if let Some(factory) = self.on_seek.clone() {
            let duration = self.duration;
            let px = self.px_per_sec;
            let handler = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                let secs = (d.x.max(0.0) / px.max(0.01)).clamp(0.0, duration);
                factory(secs).call(state, tx);
            });
            ruler = ruler.child(
                el().key(format!("{}-seek", self.key))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .on_drag_handler(handler)
                    .claims_drag_axis(true)
                    .touch_drag_axis(true),
            );
        }
        let mut body = col().key("tracks").w(label_w + width).gap(0.0);
        for (index, track_name) in self.tracks.iter().enumerate() {
            let mut lane = row()
                .key(format!("lane-{index}"))
                .h(self.track_height)
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
                .child(
                    el()
                        .w(label_w)
                        .h_full()
                        .px(8.0)
                        .items_center()
                        .fill(c.surface_sunken)
                        .border_sides([0.0, 1.0, 0.0, 0.0], c.border_subtle)
                        .child(text(track_name.clone()).font(t.typography.caption).color(c.text_muted).truncate()),
                );
            let mut strip = el()
                .key(format!("{}-strip-{index}", self.key))
                .w(width)
                .h_full()
                .fill(if index % 2 == 0 { c.surface } else { c.surface_sunken });
            for clip in self.clips.iter().filter(|clip| clip.track == index) {
                let color = tone_color(t, clip.tone);
                let mut chip = row()
                    .key(format!("{}-clip-{}", self.key, key_slug(&clip.id)))
                    .absolute(clip.start * self.px_per_sec + 2.0, 6.0)
                    .w((clip.duration * self.px_per_sec - 4.0).max(16.0))
                    .h(self.track_height - 12.0)
                    .px(6.0)
                    .items_center()
                    .radius(t.radius.sm)
                    .fill(color.mix(c.surface, if t.dark { 0.62 } else { 0.76 }))
                    .border(1.0, color.alpha(0.6))
                    .child(text(clip.label.clone()).font(t.typography.caption).color(color.mix(c.text, 0.3)).truncate());
                if let Some(on_clip) = &self.on_clip {
                    chip = chip.preserve_focus_on_press(true).focusable(true).press_on_return();
                    chip = t.focus(chip.chain_on_press(on_clip(&clip.id)));
                }
                strip = strip.child(chip);
            }
            // Playhead line inside each lane.
            strip = strip.child(el().absolute(self.playhead * self.px_per_sec, 0.0).w(2.0).h_full().fill(c.danger.solid).a11y_hidden());
            lane = lane.child(strip);
            body = body.child(lane);
        }
        let header_row = row().key("header").w(label_w + width).h(24.0).items_center().border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle).child(
            el()
                .w(label_w)
                .h_full()
                .px(8.0)
                .items_center()
                .fill(c.surface_sunken)
                .child(text(t.labels.tracks.clone()).font(t.typography.caption).color(c.text_subtle)),
        ).child(ruler).child(
            el().key(format!("{}-playhead-cap", self.key))
                .absolute(label_w + self.playhead * self.px_per_sec - 4.0, 0.0)
                .size(8.0, 8.0)
                .radius(Radius::FULL)
                .fill(c.danger.solid)
                .shadow(1.0, 2.0, Color::BLACK.alpha(0.3))
                .a11y_hidden(),
        );
        let content = col().key("content").w(label_w + width).gap(0.0).child(header_row).child(body);
        let scroll_key = format!("{}-scroll", self.key);
        let viewport = row().key(&scroll_key).scroll_x().child(content);
        with_scroll_bar(viewport, &scroll_key, ScrollAxis::Horizontal, t)
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
    }
}

// ============================================================================================
// MediaViewer
// ============================================================================================

pub(super) type ZoomFn = Rc<dyn Fn(f32) -> TxHandler>;
pub(super) type PanFn = Rc<dyn Fn(f32, f32) -> TxHandler>;
pub(super) type ResetFn = Rc<dyn Fn() -> TxHandler>;
