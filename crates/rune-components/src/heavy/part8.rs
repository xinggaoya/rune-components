
use super::*;

/// Zoomable, pannable media viewer: wraps content in a clipped viewport with zoom controls and
/// drag-to-pan.
///
/// ```ignore
/// MediaViewer::new("preview", image_el)
///     .zoom(s.zoom)
///     .pan(s.pan)
///     .height(360.0)
///     .on_zoom(|s: &mut App, zoom, _: &mut Tx| s.zoom = zoom)
///     .on_pan(|s: &mut App, x, y, _: &mut Tx| s.pan = [x, y])
///     .build(&theme)
/// ```
pub struct MediaViewer {
    pub(super) key: String,
    pub(super) content: Option<El>,
    pub(super) zoom: f32,
    pub(super) pan: [f32; 2],
    pub(super) min_zoom: f32,
    pub(super) max_zoom: f32,
    pub(super) height: f32,
    pub(super) controls: bool,
    pub(super) on_zoom: Option<ZoomFn>,
    pub(super) on_pan: Option<PanFn>,
    pub(super) on_reset: Option<ResetFn>,
}

impl MediaViewer {
    pub fn new(key: impl Into<String>, content: El) -> Self {
        Self {
            key: key.into(),
            content: Some(content),
            zoom: 1.0,
            pan: [0.0, 0.0],
            min_zoom: 0.25,
            max_zoom: 4.0,
            height: 320.0,
            controls: true,
            on_zoom: None,
            on_pan: None,
            on_reset: None,
        }
    }

    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = if zoom.is_finite() { zoom.clamp(self.min_zoom, self.max_zoom) } else { 1.0 };
        self
    }

    pub fn pan(mut self, x: f32, y: f32) -> Self {
        self.pan = [x, y];
        self
    }

    pub fn zoom_range(mut self, min: f32, max: f32) -> Self {
        self.min_zoom = min.clamp(0.1, 1.0);
        self.max_zoom = max.max(self.min_zoom);
        self.zoom = self.zoom.clamp(self.min_zoom, self.max_zoom);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    pub fn on_zoom<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_zoom = Some(Rc::new(move |zoom: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, zoom, tx))
        }));
        self
    }

    pub fn on_pan<S: 'static>(mut self, f: impl Fn(&mut S, f32, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_pan = Some(Rc::new(move |x: f32, y: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, x, y, tx))
        }));
        self
    }

    /// Called when the reset button or a double-click on the stage asks to restore zoom and pan.
    /// Without it, the reset button restores zoom to 100%.
    pub fn on_reset<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_reset = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        // The zoomable stage: content is scaled and offset inside a clipped, pannable viewport.
        let mut stage = el()
            .key(format!("{}-stage", self.key))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .center();
        if let Some(content) = self.content {
            stage = stage.child(content.scale(self.zoom).offset(self.pan[0], self.pan[1]).transition(Transition::opacity()));
        }
        let mut viewport = el()
            .key(format!("{}-viewport", self.key))
            .w_full()
            .h(self.height)
            .fill(c.surface_sunken)
            .radius(t.radius.lg)
            .clip_rounded(t.radius.lg)
            .child(stage);
        if let Some(on_pan) = self.on_pan.clone() {
            let start = self.pan;
            let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| {
                if d.phase != Phase::Move || (d.dx == 0.0 && d.dy == 0.0) {
                    return;
                }
                let nx = start[0] + d.dx;
                let ny = start[1] + d.dy;
                on_pan(nx, ny).call(state, tx);
            });
            viewport = viewport.on_drag_handler(drag).touch_drags_at_once();
        }
        let reset: Option<TxHandler> = match (&self.on_reset, &self.on_zoom) {
            (Some(factory), _) => Some(factory()),
            (None, Some(on_zoom)) => Some(on_zoom(1.0)),
            _ => None,
        };
        if let Some(handler) = reset.clone() {
            viewport = viewport.on_double_press(handler);
        }
        let mut root = col().key(self.key.clone()).w_full().gap(8.0).child(viewport);
        if self.controls {
            let mut bar = row().key("controls").gap(6.0).items_center();
            let zoom_btn = |icon: &'static Icon, label: String, next: f32, enabled: bool| -> El {
                let enabled = enabled && self.on_zoom.is_some();
                let mut acts = Acts::new();
                if enabled
                    && let Some(on_zoom) = &self.on_zoom {
                        let handler: TxHandler = on_zoom(next);
                        acts.press_handler(handler);
                    }
                let button = row()
                    .role("button")
                    .label(label)
                    .size(28.0, 28.0)
                    .center()
                    .radius(t.radius.sm)
                    .fill(c.surface)
                    .border(1.0, c.border)
                    .hover_fill(c.surface_hover)
                    .child(glyph(icon, 13.0, if enabled { c.text } else { c.text_disabled }));
                acts.apply(button.focusable(enabled).press_on_return(), enabled)
            };
            let step = 0.25;
            bar = bar
                .child(zoom_btn(&rune_icons::ZOOM_OUT, t.labels.zoom_out.clone(), (self.zoom - step).max(self.min_zoom), self.zoom > self.min_zoom).key(format!("{}-zoom-out", self.key)))
                .child(
                    text(format!("{:.0}%", self.zoom * 100.0))
                        .key(format!("{}-zoom-value", self.key))
                        .font(t.typography.small_strong)
                        .color(c.text_muted)
                        .min_w(48.0)
                        .align(rune::Align::Center),
                )
                .child(zoom_btn(&rune_icons::ZOOM_IN, t.labels.zoom_in.clone(), (self.zoom + step).min(self.max_zoom), self.zoom < self.max_zoom).key(format!("{}-zoom-in", self.key)))
                .child({
                    let mut acts = Acts::new();
                    if let Some(handler) = &reset {
                        acts.press_handler(handler.clone());
                    }
                    let button = row()
                        .role("button")
                        .label(t.labels.reset_view.clone())
                        .size(28.0, 28.0)
                        .center()
                        .radius(t.radius.sm)
                        .fill(c.surface)
                        .border(1.0, c.border)
                        .hover_fill(c.surface_hover)
                        .child(glyph(&rune_icons::REFRESH, 13.0, if reset.is_some() { c.text } else { c.text_disabled }));
                    acts.apply(button.focusable(reset.is_some()).press_on_return(), reset.is_some()).key(format!("{}-zoom-reset", self.key))
                });
            root = root.child(bar);
        }
        root
    }
}
