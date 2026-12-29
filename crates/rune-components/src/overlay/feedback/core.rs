
use super::*;

pub(super) type CloseFactory = Rc<dyn Fn() -> TxHandler>;
pub(super) type BoolFactory = Rc<dyn Fn(bool) -> TxHandler>;

pub(super) fn close_factory<S: 'static>(f: impl Fn(&mut S) + 'static) -> CloseFactory {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
    })
}

pub(super) fn close_tx_factory<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> CloseFactory {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
    })
}

// ============================================================================================
// HoverCard
// ============================================================================================

/// Rich preview card shown while the pointer rests on a trigger.
///
/// ```ignore
/// HoverCard::new("member-card")
///     .trigger(Avatar::new("Maya Chen").build(&theme))
///     .open(s.hover_open)
///     .on_open(|s: &mut App, hovered, _: &mut Tx| s.hover_open = hovered)
///     .title("Maya Chen")
///     .description("Staff engineer · Design systems")
///     .build(&theme, &mut layer);
/// ```
pub struct HoverCard {
    pub(super) key: String,
    pub(super) trigger: Option<El>,
    pub(super) open: bool,
    pub(super) title: Option<String>,
    pub(super) description: Option<String>,
    pub(super) children: Vec<El>,
    pub(super) placement: Placement,
    pub(super) gap: f32,
    pub(super) width: Option<f32>,
    pub(super) padded: bool,
    pub(super) open_delay: Duration,
    pub(super) close_delay: Duration,
    pub(super) on_open: Option<BoolFactory>,
}

impl HoverCard {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            trigger: None,
            open: false,
            title: None,
            description: None,
            children: Vec::new(),
            placement: Placement::BottomStart,
            gap: 6.0,
            width: Some(280.0),
            padded: true,
            open_delay: Duration::from_millis(120),
            close_delay: Duration::from_millis(80),
            on_open: None,
        }
    }

    /// Delay before hovering the trigger calls `on_open(true)` (default 120 ms).
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.open_delay = delay;
        self
    }

    /// Grace period before leaving the trigger or card calls `on_open(false)` (default 80 ms).
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.close_delay = delay;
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

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    /// Called with the hover state of the trigger (`true` while hovered).
    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_open = Some(Rc::new(move |hovered: bool| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, hovered, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let mut panel = col().key("panel").gap(6.0).padding(if self.padded { 14.0 } else { 0.0 });
        if let Some(title) = &self.title {
            panel = panel.child(text(title.clone()).font(t.typography.subheading).color(c.text));
        }
        if let Some(description) = &self.description {
            panel = panel.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        panel = panel.children(self.children);
        panel = match self.width {
            Some(w) => panel.w(w),
            None => panel.min_w(200.0),
        };
        let panel = t.elevate(
            panel.fill(c.overlay).border(1.0, c.border).radius(t.radius.lg).clip_rounded(t.radius.lg),
            ElevationLevel::Floating,
        );
        let mut trigger = self.trigger;
        let mut panel = panel;
        if let Some(factory) = self.on_open.clone() {
            let trigger_handler = BoolHandler::from_erased({
                let factory = factory.clone();
                move |state: StateAccess<'_>, hovered: bool, tx: &mut Tx| {
                    factory(hovered).call(state, tx);
                }
            });
            if let Some(trigger_el) = trigger.take() {
                trigger = Some(
                    trigger_el
                        .hover_delays(self.open_delay, self.close_delay)
                        .on_hover_change_handler(trigger_handler),
                );
            }
            let panel_handler = BoolHandler::from_erased(move |state: StateAccess<'_>, hovered: bool, tx: &mut Tx| {
                factory(hovered).call(state, tx);
            });
            panel = panel
                .hover_delays(Duration::ZERO, self.close_delay)
                .on_hover_change_handler(panel_handler);
        }
        let mut pop = HeadlessPopover::new(&self.key)
            .role("tooltip")
            .open(self.open)
            .placement(self.placement)
            .gap(self.gap)
            .wrap_trigger(false)
            .modal(false)
            .focus_return(false)
            .label(self.title.clone().unwrap_or_else(|| t.labels.preview.clone()))
            .transition(Transition::scale(0.97))
            .content(panel);
        if let Some(trigger) = trigger {
            pop = pop.trigger(trigger);
        }
        pop.build(layer)
    }
}

// ============================================================================================
// ConfirmDialog
// ============================================================================================

/// Confirmation dialog (`role="alertdialog"`) with Cancel / Confirm actions.
///
/// ```ignore
/// ConfirmDialog::new("delete-workspace", "Delete workspace?")
///     .description("This removes every project inside it.")
///     .confirm_label("Delete")
///     .danger(true)
///     .open(s.confirm_delete)
///     .on_confirm(|s: &mut App, _: &mut Tx| s.delete())
///     .on_close(|s: &mut App| s.confirm_delete = false)
///     .build(&theme, &mut layer);
/// ```
pub struct ConfirmDialog {
    pub(super) key: String,
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) open: bool,
    pub(super) confirm_label: Option<String>,
    pub(super) cancel_label: Option<String>,
    pub(super) danger: bool,
    pub(super) loading: bool,
    pub(super) width: f32,
    pub(super) on_confirm: Option<CloseFactory>,
    pub(super) on_close: Option<CloseFactory>,
    pub(super) body: Vec<El>,
}

impl ConfirmDialog {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            open: false,
            confirm_label: None,
            cancel_label: None,
            danger: false,
            loading: false,
            width: 420.0,
            on_confirm: None,
            on_close: None,
            body: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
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

    /// Styles the confirm button as destructive.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Shows a spinner on the confirm button and disables both actions.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Extra body content shown under the description.
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    /// Called when the confirm button is pressed (the dialog stays open; clear `open` in the
    /// handler, or let [`ConfirmDialog::on_close`] run when `on_confirm` is unset).
    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(close_tx_factory(f));
        self
    }

    /// Called on Cancel, Escape, an outside press or the close button.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(close_factory(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let close = self.on_close.as_ref().map(|f| f());
        let cancel_label = self.cancel_label.clone().unwrap_or_else(|| t.labels.cancel.clone());
        let confirm_label = self.confirm_label.clone().unwrap_or_else(|| t.labels.confirm.clone());
        let mut cancel_acts = Acts::new();
        if let Some(close) = &close {
            cancel_acts.press_handler(close.clone());
        }
        let cancel = Button::new(cancel_label)
            .variant(ButtonVariant::Secondary)
            .disabled(self.loading)
            .with_acts(cancel_acts)
            .build(t)
            .key(format!("{}-cancel", self.key));
        let mut confirm_acts = Acts::new();
        if let Some(confirm) = &self.on_confirm {
            confirm_acts.press_handler(confirm());
        }
        let confirm_button = Button::new(confirm_label)
            .variant(if self.danger { ButtonVariant::Danger } else { ButtonVariant::Primary })
            .loading(self.loading)
            .disabled(self.loading)
            .with_acts(confirm_acts)
            .build(t);
        let confirm_button = match (&self.on_confirm, &close) {
            (_, Some(close)) if !self.loading => confirm_button.chain_on_press(close.clone()),
            _ => confirm_button,
        }
        .key(format!("{}-confirm", self.key));

        let footer = row().gap(8.0).items_center().justify_end().child(cancel).child(confirm_button);
        let mut dialog = Dialog::new(&self.key, self.title.clone())
            .role(DialogRole::Alert)
            .width(self.width)
            .open(self.open)
            .closable(false)
            .close_on_outside(false);
        if let Some(description) = &self.description {
            dialog = dialog.description(description.clone());
        }
        for child in self.body {
            dialog = dialog.child(child);
        }
        if let Some(close) = self.on_close.as_ref().filter(|_| !self.loading) {
            dialog = dialog.on_close_factory(close.clone());
        }
        dialog.footer(footer).build(t, layer)
    }
}

// ============================================================================================
// Drawer / Sheet
// ============================================================================================
