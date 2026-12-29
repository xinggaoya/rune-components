
use super::*;

pub(super) type IndexFn = Rc<dyn Fn(usize) -> TxHandler>;

/// Slide deck with previous/next arrows, dot indicators and a cross-fade between slides.
///
/// ```ignore
/// Carousel::new("gallery", slides, s.slide)
///     .height(220.0)
///     .on_change(|s: &mut App, index, _: &mut Tx| s.slide = index)
///     .build(&theme)
/// ```
pub struct Carousel {
    pub(super) key: String,
    pub(super) slides: Vec<El>,
    pub(super) current: usize,
    pub(super) height: f32,
    pub(super) show_arrows: bool,
    pub(super) show_dots: bool,
    pub(super) on_change: Option<IndexFn>,
    pub(super) autoplay: Option<f64>,
}

impl Carousel {
    pub fn new(key: impl Into<String>, slides: impl IntoIterator<Item = El>, current: usize) -> Self {
        Self {
            key: key.into(),
            slides: slides.into_iter().collect(),
            current,
            height: 220.0,
            show_arrows: true,
            show_dots: true,
            on_change: None,
            autoplay: None,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(60.0);
        self
    }

    pub fn show_arrows(mut self, show: bool) -> Self {
        self.show_arrows = show;
        self
    }

    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Called with the requested 0-based slide index.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_change = Some(Rc::new(move |index: usize| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, index, tx))
        }));
        self
    }

    /// Preferred autoplay interval in seconds. Drive it with `CarouselAutoplay::poll` from
    /// `AppSpec::poll` and feed the returned index back through `on_change`.
    pub fn autoplay(mut self, seconds: f64) -> Self {
        self.autoplay = Some(seconds.clamp(0.5, 3600.0));
        self
    }

    /// Configured autoplay interval, when enabled.
    pub fn autoplay_interval(&self) -> Option<f64> {
        self.autoplay
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let count = self.slides.len();
        let current = if count == 0 { 0 } else { self.current.min(count - 1) };
        let mut viewport = el()
            .key(format!("{}-viewport", self.key))
            .w_full()
            .h(self.height)
            .radius(t.radius.lg)
            .clip_rounded(t.radius.lg)
            .fill(c.surface_sunken);
        if let Some(slide) = self.slides.into_iter().nth(current) {
            viewport = viewport.child(
                slide
                    .key(format!("{}-slide-{current}", self.key))
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .transition(Transition::opacity()),
            );
        }
        let mut stage = el().key("stage").w_full().h(self.height).child(viewport);
        if self.show_arrows && count > 1 {
            let prev = if current == 0 { count - 1 } else { current - 1 };
            let next = (current + 1) % count;
            let prev_btn = {
                let mut acts = Acts::new();
                if let Some(change) = &self.on_change {
                    acts.press_handler(change(prev));
                }
                let button = row()
                    .key(format!("{}-prev", self.key))
                    .role("button")
                    .label(t.labels.previous.clone())
                    .size(32.0, 32.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(c.overlay)
                    .border(1.0, c.border)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .press_scale(0.94)
                    .child(glyph(&rune_icons::CHEVRON_LEFT, 14.0, c.text));
                t.focus(acts.apply(button.absolute(10.0, self.height * 0.5 - 16.0).focusable(true).press_on_return(), true))
            };
            let next_btn = {
                let mut acts = Acts::new();
                if let Some(change) = &self.on_change {
                    acts.press_handler(change(next));
                }
                let button = row()
                    .key(format!("{}-next", self.key))
                    .role("button")
                    .label(t.labels.next.clone())
                    .size(32.0, 32.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(c.overlay)
                    .border(1.0, c.border)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .press_scale(0.94)
                    .child(glyph(&rune_icons::CHEVRON_RIGHT, 14.0, c.text));
                
                row().key(format!("{}-next-slot", self.key)).absolute(0.0, 0.0).w_full().justify_end().pr(10.0).pt(self.height * 0.5 - 16.0).child(acts.apply(button.focusable(true).press_on_return(), true))
            };
            stage = stage.child(prev_btn).child(next_btn);
        }
        let mut root = col().key(format!("{}-carousel", self.key)).w_full().gap(8.0).child(stage);
        if self.show_dots && count > 1 {
            let mut dots = row().key(format!("{}-dots", self.key)).gap(6.0).items_center().justify_center().w_full();
            for index in 0..count {
                let active = index == current;
                let mut acts = Acts::new();
                if let Some(change) = &self.on_change
                    && !active {
                        acts.press_handler(change(index));
                    }
                let dot = el()
                    .key(format!("{}-dot-{index}", self.key))
                    .role("button")
                    .label(fill_template(&t.labels.slide, &[("{n}", &(index + 1).to_string())]))
                    .a11y_selected(active)
                    .h(8.0)
                    .animated_width(if active { 18.0 } else { 8.0 }, t.motion.disclosure)
                    .radius(Radius::FULL)
                    .fill(if active { c.accent } else { c.border_strong })
                    .hover_fill(if active { c.accent } else { c.text_muted });
                dots = dots.child(t.focus(acts.apply(dot.focusable(true).press_on_return(), true)));
            }
            root = root.child(dots);
        }
        let key_change = self.on_change.clone();
        let count_key = count;
        let current_key = current;
        let key_handler = KeyHandler::from_erased(move |mut state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
            if count_key <= 1 {
                return false;
            }
            let target = match ev.key {
                Key::Left => Some(if current_key == 0 { count_key - 1 } else { current_key - 1 }),
                Key::Right => Some((current_key + 1) % count_key),
                Key::Home => Some(0),
                Key::End => Some(count_key - 1),
                _ => None,
            };
            let Some(target) = target else { return false };
            if let Some(change) = &key_change {
                change(target).call(state.reborrow(), tx);
            }
            true
        });
        root = root.on_key_handler(key_handler);
        root
    }
}

/// Drives a [`Carousel::autoplay`] interval from `AppSpec::poll`.
#[derive(Clone, Debug)]
pub struct CarouselAutoplay {
    timeout: crate::overlay::Timeout,
    interval: std::time::Duration,
}

impl CarouselAutoplay {
    /// Creates a timer that advances every `seconds` (clamped to 0.5–3600).
    pub fn new(seconds: f64) -> Self {
        Self {
            timeout: crate::overlay::Timeout::new(),
            interval: std::time::Duration::from_secs_f64(seconds.clamp(0.5, 3600.0)),
        }
    }

    /// Call from `AppSpec::poll`: returns the next slide index when the interval elapses.
    pub fn poll(&mut self, now: f64, count: usize, current: usize, tx: &mut Tx) -> Option<usize> {
        if count <= 1 {
            return None;
        }
        if !self.timeout.is_running() {
            self.timeout.start(now, self.interval);
        }
        if self.timeout.poll(now, tx) {
            self.timeout.start(now, self.interval);
            tx.wake_after(self.interval);
            Some((current + 1) % count)
        } else {
            None
        }
    }
}

// ============================================================================================
// Watermark
// ============================================================================================
