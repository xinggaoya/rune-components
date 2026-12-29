
use super::*;

/// Bottom sheet: a [`Drawer`] docked to the bottom edge with a grab handle.
pub struct Sheet {
    pub(super) key: String,
    pub(super) title: Option<String>,
    pub(super) open: bool,
    pub(super) height: f32,
    pub(super) children: Vec<El>,
    pub(super) footer: Option<El>,
    pub(super) snap_points: Vec<f32>,
    pub(super) drag_to_close: bool,
    pub(super) on_height: Option<Rc<dyn Fn(f32) -> TxHandler>>,
    pub(super) on_close: Option<CloseFactory>,
}

impl Sheet {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: Some(title.into()),
            open: false,
            height: 320.0,
            children: Vec::new(),
            footer: None,
            snap_points: Vec::new(),
            drag_to_close: true,
            on_height: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sheet height in points (default 320).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    /// Heights the sheet snaps to after a handle drag (e.g. `[220.0, 320.0, 480.0]`).
    pub fn snap_points(mut self, points: impl IntoIterator<Item = f32>) -> Self {
        self.snap_points = points.into_iter().filter(|h| *h >= 120.0).collect();
        self
    }

    /// Dragging the handle down past 120 pt closes the sheet (default `true`).
    pub fn drag_to_close(mut self, enabled: bool) -> Self {
        self.drag_to_close = enabled;
        self
    }

    /// Called with the snapped height when the handle is dragged and released.
    pub fn on_height_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_height = Some(Rc::new(move |height: f32| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, height, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        let mut panel = col()
            .key("panel")
            .w_full()
            .h(self.height)
            .fill(c.overlay)
            .border_sides([1.0, 0.0, 0.0, 0.0], c.border)
            .radius(t.radius.xl)
            .clip_rounded(t.radius.xl)
            .transition(Transition::move_edge(Edge::Bottom));
        panel = t.elevate(panel, ElevationLevel::Overlay);
        let drag_handler = if self.snap_points.is_empty() && !self.drag_to_close {
            None
        } else {
            let start_height = self.height;
            let snaps = self.snap_points.clone();
            let drag_to_close = self.drag_to_close;
            let close_factory = self.on_close.clone();
            let height_factory = self.on_height.clone();
            Some(DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
                if d.phase != Phase::Up || d.dy.abs() < 4.0 {
                    return;
                }
                let raw_height = start_height - d.dy;
                if drag_to_close && d.dy > 120.0 {
                    if let Some(close) = &close_factory {
                        close().call(state, tx);
                    }
                    return;
                }
                let target = if snaps.is_empty() {
                    raw_height.max(120.0)
                } else {
                    snaps
                        .iter()
                        .copied()
                        .min_by(|a, b| (a - raw_height).abs().total_cmp(&(b - raw_height).abs()))
                        .unwrap_or(raw_height)
                };
                if let Some(factory) = &height_factory {
                    factory(target).call(state, tx);
                }
            }))
        };
        let mut handle = row()
            .key("handle-row")
            .w_full()
            .pt(10.0)
            .pb(6.0)
            .justify_center()
            .child(el().key("handle").w(36.0).h(4.0).radius(Radius::FULL).fill(c.border_strong).a11y_hidden());
        if let Some(handler) = drag_handler {
            handle = handle.on_drag_handler(handler).cursor(rune::Cursor::ResizeNs);
        }
        panel = panel.child(handle);
        if let Some(title) = &self.title {
            panel = panel.child(
                row()
                    .key("header")
                    .w_full()
                    .px(20.0)
                    .pb(10.0)
                    .gap(8.0)
                    .items_center()
                    .child(text(title.clone()).font(t.typography.title).color(c.text).grow(1.0)),
            );
        }
        panel = panel.child(col().key("body").w_full().grow(1.0).min_h(0.0).px(20.0).pb(16.0).gap(12.0).children(self.children));
        if let Some(footer) = self.footer {
            panel = panel.child(row().key("footer").w_full().px(20.0).py(12.0).gap(8.0).items_center().justify_end().child(footer));
        }
        let mut builder = HeadlessDialog::new(&self.key)
            .open(self.open)
            .modal(true)
            .role("dialog")
            .click_outside(true)
            .escape_dismiss(true)
            .label(self.title.clone().unwrap_or_else(|| t.labels.sheet.clone()))
            .scrim(el().fill(c.scrim).transition(Transition::opacity()))
            .layer_box(col().justify_end().items_center())
            .content(panel);
        if let Some(handler) = close {
            builder = builder.on_close_handler(handler);
        }
        builder.build(layer);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

// ============================================================================================
// Popconfirm
// ============================================================================================

/// Small anchored confirmation bubble opened by a trigger.
///
/// ```ignore
/// Popconfirm::new("remove-tag", "Remove this tag?")
///     .trigger(IconButton::new(&icons::TRASH).label("Delete").build(&theme))
///     .open(s.popconfirm_open)
///     .on_confirm(|s: &mut App, _: &mut Tx| s.remove())
///     .on_close(|s: &mut App| s.popconfirm_open = false)
///     .build(&theme, &mut layer);
/// ```
pub struct Popconfirm {
    pub(super) key: String,
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) trigger: Option<El>,
    pub(super) open: bool,
    pub(super) confirm_label: Option<String>,
    pub(super) cancel_label: Option<String>,
    pub(super) danger: bool,
    pub(super) placement: Placement,
    pub(super) on_confirm: Option<CloseFactory>,
    pub(super) on_close: Option<CloseFactory>,
}

impl Popconfirm {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            trigger: None,
            open: false,
            confirm_label: None,
            cancel_label: None,
            danger: false,
            placement: Placement::Top,
            on_confirm: None,
            on_close: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = Some(label.into());
        self
    }

    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(close_tx_factory(f));
        self
    }

    /// Called on Cancel, Escape or an outside press.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        let mut panel = col().key("panel").gap(6.0).padding(12.0).w(240.0);
        panel = panel.child(text(self.title.clone()).font(t.typography.ui_strong).color(c.text).wrap());
        if let Some(description) = &self.description {
            panel = panel.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        let mut cancel_acts = Acts::new();
        if let Some(close) = &close {
            cancel_acts.press_handler(close.clone());
        }
        let cancel = Button::new(self.cancel_label.clone().unwrap_or_else(|| t.labels.cancel.clone()))
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Small)
            .disabled(close.is_none())
            .with_acts(cancel_acts)
            .build(t);
        let mut confirm_acts = Acts::new();
        if let Some(confirm) = &self.on_confirm {
            confirm_acts.press_handler(confirm());
        }
        let mut confirm = Button::new(self.confirm_label.clone().unwrap_or_else(|| t.labels.confirm.clone()))
            .variant(if self.danger { ButtonVariant::Danger } else { ButtonVariant::Primary })
            .size(ControlSize::Small)
            .disabled(self.on_confirm.is_none())
            .with_acts(confirm_acts)
            .build(t);
        if let (Some(_), Some(close)) = (&self.on_confirm, &close) {
            confirm = confirm.chain_on_press(close.clone());
        }
        panel = panel.child(
            row()
                .key("actions")
                .w_full()
                .gap(6.0)
                .items_center()
                .justify_end()
                .pt(4.0)
                .child(cancel.key(format!("{}-cancel", self.key)))
                .child(confirm.key(format!("{}-confirm", self.key))),
        );
        let panel = t.elevate(
            panel.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg),
            ElevationLevel::Floating,
        );
        let mut pop = HeadlessPopover::new(&self.key)
            .role("alertdialog")
            .has_popup(Some(HasPopup::Dialog))
            .open(self.open)
            .placement(self.placement)
            .gap(6.0)
            .wrap_trigger(false)
            .label(self.title.clone())
            .transition(Transition::scale(0.97))
            .content(panel);
        if let Some(trigger) = self.trigger {
            pop = pop.trigger(trigger);
        }
        if let Some(close) = close {
            pop = pop.on_close_handler(close);
        }
        pop.build(layer)
    }
}

// ============================================================================================
// Notification
// ============================================================================================
