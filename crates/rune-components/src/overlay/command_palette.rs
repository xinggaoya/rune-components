//! Command palette: a modal, searchable list of commands with keyboard navigation.

use std::rc::Rc;

use rune::{El, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, Transition, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Dialog as HeadlessDialog, EditActs, TextField, format_shortcut};
use rune_tokens::{ControlSize, ElevationLevel, Theme};

use crate::primitives::ScrollArea;
use crate::style::{glyph, key_slug};

/// One command shown in a [`CommandPalette`].
#[derive(Clone, Debug)]
pub struct CommandItem {
    id: String,
    label: String,
    group: Option<String>,
    shortcut: Option<String>,
    icon: Option<&'static rune::Icon>,
    keywords: String,
    disabled: bool,
}

impl CommandItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), group: None, shortcut: None, icon: None, keywords: String::new(), disabled: false }
    }

    /// Section heading the command is listed under.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Accelerator hint shown at the trailing edge, e.g. `"cmd+k"`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Extra search terms (space-separated) matched in addition to the label and group.
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let haystack = format!(
            "{} {} {}",
            self.label.to_lowercase(),
            self.group.as_deref().unwrap_or("").to_lowercase(),
            self.keywords.to_lowercase()
        );
        q.split_whitespace().all(|word| haystack.contains(word))
    }
}

type CloseFactory = Rc<dyn Fn() -> TxHandler>;
type ActiveFactory = Rc<dyn Fn(Option<String>) -> TxHandler>;
type RunFactory = Rc<dyn Fn(String) -> TxHandler>;

/// Modal command palette with grouped results, search filtering and arrow/Enter navigation.
///
/// ```ignore
/// CommandPalette::new("palette", &s.palette_query, &s.commands)
///     .open(s.palette_open)
///     .active(s.palette_active.as_deref())
///     .on_edit(|s: &mut App| &mut s.palette_query)
///     .on_active(|s: &mut App, value, _: &mut Tx| s.palette_active = value.map(str::to_owned))
///     .on_run(|s: &mut App, id, _: &mut Tx| s.run_command(id))
///     .on_close(|s: &mut App| s.palette_open = false)
///     .build(&theme, &mut layer);
/// ```
pub struct CommandPalette<'a> {
    key: String,
    open: bool,
    query: &'a TextEdit,
    items: Vec<CommandItem>,
    active: Option<String>,
    placeholder: Option<String>,
    label: Option<String>,
    width: f32,
    edits: EditActs,
    on_close: Option<CloseFactory>,
    on_active: Option<ActiveFactory>,
    on_run: Option<RunFactory>,
}

impl<'a> CommandPalette<'a> {
    /// `query` is the `TextEdit` holding the search draft.
    pub fn new(key: impl Into<String>, query: &'a TextEdit, items: impl IntoIterator<Item = CommandItem>) -> Self {
        Self {
            key: key.into(),
            open: false,
            query,
            items: items.into_iter().collect(),
            active: None,
            placeholder: None,
            label: None,
            width: 560.0,
            edits: EditActs::new(),
            on_close: None,
            on_active: None,
            on_run: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Value of the highlighted command (the keyboard cursor).
    pub fn active(mut self, active: Option<&str>) -> Self {
        self.active = active.map(str::to_owned);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Accessible name (defaults to `theme.labels.command_placeholder`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(320.0);
        self
    }

    /// Binds the query editor.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    /// Called when arrow keys / Home / End move the highlight.
    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_active = Some(Rc::new(move |value: Option<String>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value.as_deref(), tx))
        }));
        self
    }

    /// Called with the command id when a row is pressed or Enter activates the highlight.
    pub fn on_run<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_run = Some(Rc::new(move |id: String| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    /// Called on Escape, an outside press or after a command ran.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_close = Some(Rc::new(move || {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
        }));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.colors;
        let close = self.on_close.as_ref().map(|f| f());
        if !self.open {
            return el().key(format!("{}-slot", self.key)).hidden(true);
        }
        let visible: Vec<&CommandItem> = self.items.iter().filter(|item| item.matches(&self.query.text)).collect();
        let navigable: Vec<String> = visible.iter().filter(|i| !i.disabled).map(|i| i.id.clone()).collect();
        let first_active = self.active.clone().filter(|v| navigable.iter().any(|x| x == v));

        // ---- search row ----
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.command_placeholder.clone());
        let raw = text_input(self.query, t.typography.body)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(c.text)
            .placeholder(placeholder.clone(), c.text_subtle)
            .caret(c.text, c.selection);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone().or_else(|| Some(t.labels.command_placeholder.clone())))
            .placeholder_text(placeholder)
            .with_edits(self.edits)
            .build();
        let search = row()
            .key(format!("{}-search", self.key))
            .w_full()
            .h(48.0)
            .px(14.0)
            .gap(10.0)
            .items_center()
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle)
            .child(glyph(&rune_icons::SEARCH, 16.0, c.text_muted))
            .child(field);

        // ---- results ----
        let mut list = col().key("list").w_full().role("listbox").gap(1.0).padding(6.0);
        if visible.is_empty() {
            list = list.child(
                text(t.labels.no_results.clone())
                    .key(format!("{}-empty", self.key))
                    .font(t.typography.small)
                    .color(c.text_subtle)
                    .padding(14.0),
            );
        }
        let mut last_group: Option<&str> = None;
        let active_key = first_active.as_ref().map(|id| format!("option-{}", key_slug(id)));
        let mut list = if let Some(key) = &active_key {
            list.active_descendant(key.clone())
        } else {
            list
        };
        for item in &visible {
            if let Some(group) = item.group.as_deref()
                && last_group != Some(group) {
                    list = list.child(
                        text(group.to_owned())
                            .key(format!("group-{}", key_slug(group)))
                            .font(t.typography.caption.tracking(0.05))
                            .color(c.text_subtle)
                            .px(10.0)
                            .pt(8.0)
                            .pb(2.0),
                    );
                    last_group = Some(group);
                }
            let active = first_active.as_deref() == Some(item.id.as_str());
            let mut visual = row()
                .key(format!("option-{}", key_slug(&item.id)))
                .w_full()
                .min_h(36.0)
                .px(10.0)
                .gap(10.0)
                .items_center()
                .radius(t.radius.sm)
                .fill(if active { c.accent_soft } else { rune::Color::TRANSPARENT });
            if !item.disabled && !active {
                visual = visual.hover_fill(c.surface_hover).press_fill(c.surface_active);
            }
            let mut visual = crate::style::hover_motion(visual);
            if let Some(icon) = item.icon {
                visual = visual.child(glyph(icon, 15.0, if item.disabled { c.text_disabled } else if active { c.text_accent } else { c.text_muted }));
            }
            visual = visual.child(
                text(item.label.clone())
                    .font(t.typography.ui)
                    .color(if item.disabled { c.text_disabled } else if active { c.text_accent } else { c.text })
                    .grow(1.0)
                    .truncate(),
            );
            if let Some(shortcut) = &item.shortcut {
                visual = visual.child(
                    text(format_shortcut(shortcut))
                        .font(t.typography.caption)
                        .color(c.text_subtle)
                        .px(5.0)
                        .py(1.0)
                        .radius(t.radius.xs)
                        .fill(c.surface_sunken),
                );
            }
            let mut acts = rune_headless::Acts::new();
            if let Some(run) = &self.on_run
                && !item.disabled {
                    let handler = run(item.id.clone());
                    acts.press_handler(handler);
                }
            if let Some(close) = &close
                && !item.disabled {
                    acts.press_handler(close.clone());
                }
            // The last registered handler wins in `Acts::apply`, so chain the run handler and
            // the close handler explicitly instead.
            let mut button = rune_headless::Button::new(visual)
                .label(item.label.clone())
                .disabled(item.disabled)
                .build()
                .role("option")
                .a11y_selected(active)
                .focus_selected(active);
            let _ = acts;
            if !item.disabled {
                if let Some(run) = &self.on_run {
                    button = button.chain_on_press(run(item.id.clone()));
                }
                if let Some(close) = &close {
                    button = button.chain_on_press(close.clone());
                }
            }
            list = list.child(t.focus(button));
        }
        let results = if visible.len() > 12 {
            ScrollArea::vertical().key(format!("{}-results", self.key)).child(list).build(t).w_full().max_h(360.0)
        } else {
            list
        };

        // ---- footer hint ----
        let footer = row()
            .key(format!("{}-footer", self.key))
            .w_full()
            .h(34.0)
            .px(14.0)
            .gap(12.0)
            .items_center()
            .border_sides([1.0, 0.0, 0.0, 0.0], c.border_subtle)
            .fill(c.surface_sunken)
            .child(text("↑↓").font(t.typography.caption).color(c.text_subtle))
            .child(text(t.labels.command_navigate.clone()).font(t.typography.caption).color(c.text_subtle))
            .child(text("↵").font(t.typography.caption).color(c.text_subtle))
            .child(text(t.labels.command_run.clone()).font(t.typography.caption).color(c.text_subtle))
            .child(text(t.labels.command_escape.clone()).font(t.typography.caption).color(c.text_subtle))
            .child(text(t.labels.close.clone()).font(t.typography.caption).color(c.text_subtle));

        let mut panel = col()
            .key("panel")
            .w(self.width)
            .max_w_full()
            .fill(c.overlay)
            .border(1.0, c.border)
            .radius(t.radius.xl)
            .clip_rounded(t.radius.xl)
            .overflow_hidden_or_clip()
            .child(search)
            .child(results)
            .child(footer)
            .role("dialog")
            .label(self.label.clone().unwrap_or_else(|| t.labels.command_palette.clone()));

        // Keyboard navigation over the filtered, enabled commands.
        let on_active = self.on_active.clone();
        let on_run = self.on_run.clone();
        let close_factory = self.on_close.clone();
        let nav = Rc::new(navigable);
        let nav_key = nav.clone();
        let current = first_active;
        let key_handler = KeyHandler::from_erased(move |mut state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
            let len = nav_key.len();
            let cur = current.as_deref().and_then(|v| nav_key.iter().position(|x| x == v));
            match &ev.key {
                Key::Down | Key::Up | Key::Home | Key::End => {
                    if len == 0 {
                        return false;
                    }
                    let next = match &ev.key {
                        Key::Down => cur.map_or(0, |i| (i + 1).min(len - 1)),
                        Key::Up => cur.map_or(len - 1, |i| i.saturating_sub(1)),
                        Key::Home => 0,
                        _ => len - 1,
                    };
                    if cur == Some(next) {
                        return true;
                    }
                    let value = nav_key[next].clone();
                    if let Some(factory) = &on_active {
                        factory(Some(value.clone())).call(state.reborrow(), tx);
                    }
                    tx.scroll_into_view(format!("option-{}", key_slug(&value)));
                    true
                }
                Key::Enter => {
                    let Some(i) = cur else { return false };
                    let value = nav_key[i].clone();
                    if let Some(run) = &on_run {
                        run(value).call(state.reborrow(), tx);
                    }
                    if let Some(close) = &close_factory {
                        close().call(state, tx);
                    }
                    true
                }
                _ => false,
            }
        });
        panel = t.elevate(panel, ElevationLevel::Overlay).transition(Transition::scale(0.97)).on_key_preview_handler(key_handler);
        panel = panel.key(format!("{}-panel", self.key));

        let mut dialog = HeadlessDialog::new(&self.key)
            .open(true)
            .modal(true)
            .role("dialog")
            .click_outside(true)
            .escape_dismiss(true)
            .label(self.label.clone().unwrap_or_else(|| t.labels.command_palette.clone()))
            .scrim(el().fill(c.scrim.alpha(c.scrim.a * 0.7)).transition(Transition::opacity()))
            .layer_box(col().items_center().padding(24.0).pt(90.0))
            .content(panel);
        if let Some(close) = close {
            dialog = dialog.on_close_handler(close);
        }
        dialog.build(layer);
        el().key(format!("{}-slot", self.key)).hidden(true)
    }
}

trait ClipHelper {
    fn overflow_hidden_or_clip(self) -> Self;
}

impl ClipHelper for El {
    fn overflow_hidden_or_clip(self) -> Self {
        self.clip_y()
    }
}

#[allow(dead_code)]
fn _unused(_: ControlSize) {}
