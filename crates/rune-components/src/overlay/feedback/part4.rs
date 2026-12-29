
use super::*;

/// Guided tour step card anchored to a keyed target element, with a scrim and navigation.
///
/// ```ignore
/// Tour::new("onboarding", "nav-inputs", s.tour_step, 4)
///     .open(s.tour_open)
///     .title("Inputs")
///     .description("Every field shares one set of tokens.")
///     .placement(Side::Bottom)
///     .on_step(|s: &mut App, step, _: &mut Tx| s.tour_step = step)
///     .on_finish(|s: &mut App| s.tour_open = false)
///     .on_skip(|s: &mut App| s.tour_open = false)
///     .build(&theme, &mut layer);
/// ```
pub struct Tour {
    pub(super) key: String,
    pub(super) target: String,
    pub(super) step: usize,
    pub(super) total: usize,
    pub(super) open: bool,
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) side: Side,
    pub(super) width: f32,
    pub(super) on_step: Option<Rc<dyn Fn(usize, &mut Acts)>>,
    pub(super) on_finish: Option<CloseFactory>,
    pub(super) on_skip: Option<CloseFactory>,
}

impl Tour {
    /// `step` is 0-based; `total` is the number of steps.
    pub fn new(key: impl Into<String>, target_key: impl Into<String>, step: usize, total: usize) -> Self {
        Self {
            key: key.into(),
            target: target_key.into(),
            step,
            total: total.max(1),
            open: false,
            title: String::new(),
            description: None,
            side: Side::Bottom,
            width: 300.0,
            on_step: None,
            on_finish: None,
            on_skip: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn placement(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Called with the requested step index when Back/Next is pressed.
    pub fn on_step<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_step = Some(Rc::new(move |step: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, step, tx));
        }));
        self
    }

    /// Called on the last step's Finish button.
    pub fn on_finish<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_finish = Some(close_factory(f));
        self
    }

    /// Called on Skip or Escape.
    pub fn on_skip<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_skip = Some(close_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        if !self.open {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let step = self.step.min(self.total.saturating_sub(1));
        let last = step + 1 >= self.total;
        let skip = self.on_skip.as_ref().map(|f| f());
        let finish = self.on_finish.as_ref().map(|f| f());
        let scrim_key = format!("{}-scrim", self.key);
        let mut scrim = el().key(scrim_key.clone()).fill(c.scrim.alpha(0.35)).transition(Transition::opacity());
        if let Some(skip) = skip.clone() {
            scrim = scrim.on_press(skip.clone()).on_escape_handler(skip);
        } else {
            scrim = scrim.on_press(TxHandler::any(|_| {}));
        }
        layer.push(scrim.absolute(0.0, 0.0).w_full().h_full());

        let mut card = col().key("panel").w(self.width).gap(8.0).padding(14.0);
        card = card
            .child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(
                        text(format!("{} / {}", step + 1, self.total))
                            .font(t.typography.caption)
                            .color(c.text_subtle)
                            .grow(1.0),
                    )
                    .child(
                        row()
                            .key(format!("{}-dots", self.key))
                            .gap(4.0)
                            .a11y_hidden()
                            .children((0..self.total).map(|i| {
                                el().size(if i == step { 14.0 } else { 6.0 }, 6.0).radius(Radius::FULL).fill(if i == step { c.accent } else { c.border_strong })
                            })),
                    ),
            )
            .child(text(self.title.clone()).font(t.typography.subheading).color(c.text).wrap());
        if let Some(description) = &self.description {
            card = card.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        let mut actions = row().key("actions").w_full().gap(6.0).items_center().pt(4.0);
        let mut skip_acts = Acts::new();
        if let Some(skip) = &skip {
            skip_acts.press_handler(skip.clone());
        }
        actions = actions.child(
            Button::new(t.labels.skip.clone())
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Small)
                .with_acts(skip_acts)
                .build(t)
                .key(format!("{}-skip", self.key)),
        );
        actions = actions.child(el().grow(1.0));
        if step > 0 {
            let mut acts = Acts::new();
            if let Some(on_step) = &self.on_step {
                on_step(step - 1, &mut acts);
            }
            actions = actions.child(
                Button::new(t.labels.previous.clone())
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .with_acts(acts)
                    .build(t)
                    .key(format!("{}-prev", self.key)),
            );
        }
        let next_label = if last { t.labels.done.clone() } else { t.labels.next.clone() };
        let mut next_acts = Acts::new();
        if last {
            if let Some(finish) = &finish {
                next_acts.press_handler(finish.clone());
            }
        } else if let Some(on_step) = &self.on_step {
            on_step(step + 1, &mut next_acts);
        }
        actions = actions.child(
            Button::new(next_label)
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Small)
                .with_acts(next_acts)
                .build(t)
                .key(format!("{}-next", self.key)),
        );
        card = card.child(actions);
        if let Some(skip) = &skip {
            card = card.on_escape_handler(skip.clone());
        }
        let card = t.elevate(
            card.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg),
            ElevationLevel::Overlay,
        );
        let anchored = card
            .key(format!("{}-card", self.key))
            .anchored(self.target.clone(), self.side, Align::Start, 12.0)
            .transition(Transition::scale(0.97));
        layer.push(anchored);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

// ============================================================================================
// LoadingOverlay
// ============================================================================================

/// Scrim with a spinner shown while a region or the whole window is busy.
///
/// ```ignore
/// LoadingOverlay::new("saving", s.saving).label("Saving changes…").build(&theme, &mut layer);
/// ```
pub struct LoadingOverlay {
    pub(super) key: String,
    pub(super) open: bool,
    pub(super) label: Option<String>,
    pub(super) blur: bool,
    pub(super) scrim: Option<f32>,
    pub(super) delay_ms: u64,
}
