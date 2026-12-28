//! Modal and non-modal dialogs.

use std::rc::Rc;

use rune::{El, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless::{Acts, Dialog as HeadlessDialog};
use rune_tokens::{ElevationLevel, Theme};

use crate::button::{IconButton, IconButtonVariant};

/// ARIA role of a [`Dialog`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogRole {
    /// Standard dialog (`role="dialog"`).
    #[default]
    Dialog,
    /// Alert dialog (`role="alertdialog"`): for confirmations that need an explicit decision.
    Alert,
}

/// Modal dialog with title, description, body, footer and focus management.
///
/// Mounted into the overlay layer while `open` is true; the headless dialog traps focus, makes
/// the window behind it inert, closes on Escape / outside press and returns focus to the trigger.
///
/// ```ignore
/// Dialog::new("invite", "Invite teammate")
///     .description("They will receive an email invitation.")
///     .open(s.invite_open)
///     .on_close(|s: &mut App| s.invite_open = false)
///     .width(460.0)
///     .body_padded(true)
///     .child(invite_form)
///     .footer(footer_buttons)
///     .build(&theme, &mut layer);
/// ```
pub struct Dialog {
    key: String,
    title: String,
    description: Option<String>,
    open: bool,
    modal: bool,
    role: DialogRole,
    width: f32,
    body_padded: bool,
    close_on_outside: bool,
    close_on_escape: bool,
    closable: bool,
    close_label: Option<String>,
    children: Vec<El>,
    footer: Option<El>,
    on_close: Option<Rc<dyn Fn() -> TxHandler>>,
    focus_return: Option<String>,
}

impl Dialog {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            open: false,
            modal: true,
            role: DialogRole::Dialog,
            width: 480.0,
            body_padded: false,
            close_on_outside: true,
            close_on_escape: true,
            closable: true,
            close_label: None,
            children: Vec::new(),
            footer: None,
            on_close: None,
            focus_return: None,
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

    /// Modal (default) traps focus and inerts the window behind it.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn role(mut self, role: DialogRole) -> Self {
        self.role = role;
        self
    }

    /// Panel width in points (default 480).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(200.0);
        self
    }

    /// Adds body padding (20 pt horizontal); off by default so edge-to-edge content can run
    /// flush with the panel.
    pub fn body_padded(mut self, padded: bool) -> Self {
        self.body_padded = padded;
        self
    }

    /// Panel height hugs its content (always true; kept for API familiarity).
    pub fn fit(self) -> Self {
        self
    }

    pub fn close_on_outside(mut self, close: bool) -> Self {
        self.close_on_outside = close;
        self
    }

    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Shows the header close button (default `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Footer element placed under a hairline (usually a row of buttons aligned to the end).
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Key of the trigger that gets focus back when the dialog closes.
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return = Some(trigger_key.into());
        self
    }

    /// Dismissal callback (Escape, outside press, close button).
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    /// Like [`Dialog::on_close`] with access to the transaction.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
        }));
        self
    }

    pub(crate) fn on_close_factory(mut self, factory: Rc<dyn Fn() -> TxHandler>) -> Self {
        self.on_close = Some(factory);
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        let key = self.key.clone();

        let mut header = row().key("header").w_full().px(20.0).pt(18.0).gap(12.0).items_center();
        let mut titles = col().key("titles").grow(1.0).min_w(0.0).gap(2.0);
        titles = titles.child(text(self.title.clone()).font(t.typography.title).color(c.text));
        if let Some(description) = &self.description {
            titles = titles.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
        }
        header = header.child(titles);
        if self.closable {
            let mut acts = Acts::new();
            if let Some(handler) = &close {
                acts.press_handler(handler.clone());
            }
            let label = self.close_label.clone().unwrap_or_else(|| t.labels.close.clone());
            header = header.child(
                IconButton::new(&rune_icons::X)
                    .label(label)
                    .variant(IconButtonVariant::Ghost)
                    .size(rune_tokens::ControlSize::Small)
                    .key("close")
                    .with_acts(acts)
                    .build(t),
            );
        }

        let mut panel = col()
            .key("panel")
            .w(self.width)
            .shrink()
            .fill(c.overlay)
            .border(1.0, c.border)
            .radius(t.radius.xl)
            .clip_rounded(t.radius.xl)
            .child(header);

        if !self.children.is_empty() {
            let body = if self.body_padded {
                col().key("body").w_full().px(20.0).pt(14.0).pb(18.0).gap(12.0).children(self.children)
            } else {
                col().key("body").w_full().pt(14.0).gap(12.0).children(self.children)
            };
            panel = panel.child(body);
        }

        if let Some(footer) = self.footer {
            panel = panel
                .child(el().key("footer-rule").w_full().h(1.0).fill(c.border_subtle))
                .child(row().key("footer").w_full().px(20.0).py(14.0).gap(8.0).items_center().justify_end().child(footer));
        }

        let panel = t.elevate(panel, ElevationLevel::Overlay).transition(Transition::scale(0.96));

        let role = match self.role {
            DialogRole::Dialog => "dialog",
            DialogRole::Alert => "alertdialog",
        };
        let mut builder = HeadlessDialog::new(&key)
            .open(self.open)
            .modal(self.modal)
            .role(role)
            .click_outside(self.close_on_outside)
            .escape_dismiss(self.close_on_escape)
            .close_disabled(self.modal && close.is_none())
            .label(self.title.clone())
            .scrim(el().fill(c.scrim).transition(Transition::opacity()))
            .layer_box(col().padding(24.0).center())
            .content(panel);
        if let Some(description) = &self.description {
            builder = builder.description(description.clone());
        }
        if let Some(handler) = close {
            builder = builder.on_close_handler(handler);
        }
        if let Some(focus_return) = self.focus_return {
            builder = builder.focus_return(focus_return);
        }
        builder.build(layer);
        el().key(format!("{key}-slot")).hidden(true)
    }
}
