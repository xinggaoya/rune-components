
use super::*;

pub(super) type FindFactory = Rc<dyn Fn() -> TxHandler>;

/// In-page find bar: query box, match counter, previous/next and close.
///
/// ```ignore
/// FindBar::new("find", &s.find_query)
///     .open(s.find_open)
///     .matches(s.find_total, s.find_current)
///     .on_edit(|s: &mut App| &mut s.find_query)
///     .on_next(|s: &mut App| s.find_step(1))
///     .on_prev(|s: &mut App| s.find_step(-1))
///     .on_close(|s: &mut App| s.find_open = false)
///     .build(&theme)
/// ```
pub struct FindBar<'a> {
    pub(super) key: String,
    pub(super) query: &'a TextEdit,
    pub(super) open: bool,
    pub(super) matches: Option<(usize, usize)>,
    pub(super) placeholder: Option<String>,
    pub(super) edits: EditActs,
    pub(super) on_next: Option<FindFactory>,
    pub(super) on_prev: Option<FindFactory>,
    pub(super) on_close: Option<FindFactory>,
}

impl<'a> FindBar<'a> {
    pub fn new(key: impl Into<String>, query: &'a TextEdit) -> Self {
        Self {
            key: key.into(),
            query,
            open: true,
            matches: None,
            placeholder: None,
            edits: EditActs::new(),
            on_next: None,
            on_prev: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `(total, current)` where `current` is 1-based (`0` when there is no match).
    pub fn matches(mut self, total: usize, current: usize) -> Self {
        self.matches = Some((total, current));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        self.edits.edit(move |s: &mut S| lens(s));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_next<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_next = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    pub fn on_prev<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_prev = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        if !self.open {
            return el().key(format!("{}-find-bar", self.key)).hidden(true);
        }
        let placeholder = self.placeholder.unwrap_or_else(|| t.labels.search_placeholder.clone());
        let raw = text_input(self.query, t.typography.ui)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(c.text)
            .placeholder(placeholder.clone(), c.text_subtle)
            .caret(c.text, c.selection);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(Some(t.labels.search.clone()))
            .placeholder_text(placeholder)
            .with_edits(self.edits)
            .build();
        let mut bar = row()
            .key(format!("{}-find-bar", self.key))
            .w_full()
            .max_w(420.0)
            .h(40.0)
            .pl(10.0)
            .pr(4.0)
            .gap(6.0)
            .items_center()
            .radius(t.radius.lg)
            .fill(c.overlay)
            .border(1.0, c.border)
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .role("search");
        bar = bar.child(glyph(&rune_icons::SEARCH, 14.0, c.text_subtle)).child(field);
        if let Some((total, current)) = self.matches {
            let (text_label, ink) = if total == 0 {
                (if self.query.text.is_empty() { String::new() } else { t.labels.no_matches.clone() }, c.danger.fg)
            } else {
                (format!("{current} {} {total}", t.labels.of), c.text_muted)
            };
            if !text_label.is_empty() {
                bar = bar.child(
                    text(text_label)
                        .key(format!("{}-count", self.key))
                        .font(t.typography.caption)
                        .color(ink)
                        .live_region(rune::LiveRegion::Polite),
                );
            }
        }
        let icon_button = |icon: &'static Icon, label: String, action: Option<&FindFactory>, suffix: &str, enabled: bool| -> El {
            let mut acts = Acts::new();
            if let Some(action) = action
                && enabled {
                    acts.press_handler(action());
                }
            IconButton::new(icon)
                .label(label)
                .variant(IconButtonVariant::Ghost)
                .size(ControlSize::Small)
                .disabled(!enabled)
                .with_acts(acts)
                .build(t)
                .key(format!("{}-{suffix}", self.key))
        };
        bar = bar
            .child(icon_button(&rune_icons::CHEVRON_UP, t.labels.previous.clone(), self.on_prev.as_ref(), "prev", self.on_prev.is_some()))
            .child(icon_button(&rune_icons::CHEVRON_DOWN, t.labels.next.clone(), self.on_next.as_ref(), "next", self.on_next.is_some()))
            .child(icon_button(&rune_icons::X, t.labels.close.clone(), self.on_close.as_ref(), "close", self.on_close.is_some()));
        let key_next = self.on_next.clone();
        let key_prev = self.on_prev.clone();
        let key_close = self.on_close.clone();
        let key_handler = KeyHandler::from_erased(move |mut state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| match ev.key {
            Key::Escape => {
                if let Some(factory) = &key_close {
                    factory().call(state, tx);
                    true
                } else {
                    false
                }
            }
            Key::Enter if ev.mods.shift => {
                if let Some(factory) = &key_prev {
                    factory().call(state.reborrow(), tx);
                    true
                } else {
                    false
                }
            }
            Key::Enter => {
                if let Some(factory) = &key_next {
                    factory().call(state, tx);
                    true
                } else {
                    false
                }
            }
            _ => false,
        });
        bar = bar.on_key_preview_handler(key_handler);
        let mut card = bar;
        card = t.elevate(card, rune_tokens::ElevationLevel::Floating);
        card.transition(rune::Transition::offset(0.0, -8.0))
    }
}

// ============================================================================================
// Upload
// ============================================================================================
