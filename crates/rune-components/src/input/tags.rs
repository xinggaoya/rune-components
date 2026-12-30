//! Tag input: free-form chips created with Enter or comma, removable individually.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use rune::{El, Icon, Key, KeyEvent, TextEdit, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::style::{glyph, icon_gap, key_slug};

type AddList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &str, &mut Tx)>>>>;
type RemoveList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &str, &mut Tx)>>>>;
type TagFactory = Rc<dyn Fn(String) -> TxHandler>;

fn factory<S: 'static>(f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> TagFactory {
    let f = Rc::new(f);
    Rc::new(move |tag: String| {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &tag, tx))
    })
}

/// Multi-value tag input bound to a `TextEdit` for the draft text and a slice of tags in app state.
///
/// ```ignore
/// TagsInput::new("topics", &s.topics, &s.topic_draft)
///     .label("Topics")
///     .placeholder("Add a topic…")
///     .max(5)
///     .on_edit(|s: &mut App| &mut s.topic_draft)
///     .on_add(|s: &mut App, tag, _: &mut Tx| s.topics.push(tag.to_owned()))
///     .on_remove(|s: &mut App, tag, _: &mut Tx| s.topics.retain(|t| t != tag))
///     .build(&theme)
/// ```
pub struct TagsInput<'a> {
    key: String,
    tags: &'a [String],
    edit: &'a TextEdit,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    placeholder: Option<String>,
    size: ControlSize,
    width: Option<f32>,
    max: Option<usize>,
    allow_duplicates: bool,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    edits: EditActs,
    add_list: Option<Rc<dyn Any>>,
    remove_list: Option<Rc<dyn Any>>,
    on_add_factory: Option<TagFactory>,
    on_remove_factory: Option<TagFactory>,
}

impl<'a> TagsInput<'a> {
    /// `edit` holds the draft text for the next tag.
    pub fn new(key: impl Into<String>, tags: &'a [String], edit: &'a TextEdit) -> Self {
        Self {
            key: key.into(),
            tags,
            edit,
            label: None,
            description: None,
            error: None,
            placeholder: None,
            size: ControlSize::Regular,
            width: None,
            max: None,
            allow_duplicates: false,
            invalid: false,
            disabled: false,
            read_only: false,
            edits: EditActs::new(),
            add_list: None,
            remove_list: None,
            on_add_factory: None,
            on_remove_factory: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        if !error.is_empty() {
            self.invalid = true;
        }
        self.error = Some(error);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Maximum number of tags; when reached the draft editor is disabled and a hint is shown.
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Allows the same tag text more than once (default `false`: duplicates are ignored).
    pub fn allow_duplicates(mut self, allow: bool) -> Self {
        self.allow_duplicates = allow;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Binds the draft editor. Enter or comma commits the draft through [`TagsInput::on_add`];
    /// Backspace in an empty draft removes the last tag.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens_edit = lens.clone();
        self.edits.edit(move |s: &mut S| lens_edit(s));

        let add_list: AddList<S> = Rc::new(RefCell::new(Vec::new()));
        let remove_list: RemoveList<S> = Rc::new(RefCell::new(Vec::new()));
        self.add_list = Some(add_list.clone());
        self.remove_list = Some(remove_list.clone());

        let tags_snapshot: Vec<String> = self.tags.to_vec();
        let max = self.max;
        let allow_duplicates = self.allow_duplicates;
        let lens_key = lens.clone();
        let add_list_key = add_list.clone();
        let add_list_change = add_list.clone();
        let tags_for_change = tags_snapshot.clone();
        let lens_change = lens.clone();
        self.edits.change(move |s: &mut S, tx: &mut Tx| {
            let draft = lens_change(s).text.clone();
            if !draft.contains(',') && !draft.contains('\n') {
                return;
            }
            let trailing = draft.ends_with(',') || draft.ends_with('\n');
            let mut tokens: Vec<String> = draft
                .split([',', '\n'])
                .map(|t| t.trim().to_owned())
                .filter(|t| !t.is_empty())
                .collect();
            if !trailing {
                tokens.pop();
            }
            if tokens.is_empty() {
                return;
            }
            let keep = draft.rsplit([',', '\n']).next().unwrap_or("").trim_start().to_owned();
            let mut seen = tags_for_change.clone();
            for token in tokens {
                if !allow_duplicates && seen.contains(&token) {
                    continue;
                }
                if max.is_some_and(|limit| seen.len() >= limit) {
                    break;
                }
                let current = add_list_change.borrow().clone();
                for listener in current {
                    listener(s, &token, tx);
                }
                seen.push(token);
            }
            let edit = lens_change(s);
            edit.replace_text(keep.clone());
            edit.set_caret(keep.len());
            tx.instant();
        });
        self.edits.key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            let commit = |s: &mut S, tx: &mut Tx, text: String| {
                if !allow_duplicates && tags_snapshot.iter().any(|tag| tag == &text) {
                    return;
                }
                let current = add_list_key.borrow().clone();
                for listener in current {
                    listener(s, &text, tx);
                }
            };
            let at_max = max.is_some_and(|max| tags_snapshot.len() >= max);
            match &ev.key {
                Key::Enter => {
                    let draft = lens_key(s).text.trim().to_owned();
                    if draft.is_empty() || at_max {
                        return false;
                    }
                    lens_key(s).clear();
                    commit(s, tx, draft);
                    tx.instant();
                    true
                }
                Key::Text(t) if t == "," => {
                    let draft = lens_key(s).text.trim().to_owned();
                    if draft.is_empty() || at_max {
                        return true;
                    }
                    lens_key(s).clear();
                    commit(s, tx, draft);
                    tx.instant();
                    true
                }
                Key::Backspace if lens_key(s).text.is_empty() => {
                    let Some(last) = tags_snapshot.last() else { return false };
                    let current = remove_list.borrow().clone();
                    for listener in current {
                        listener(s, last, tx);
                    }
                    true
                }
                _ => false,
            }
        });
        self
    }

    /// Called with a trimmed tag when Enter or comma commits it. Call after [`TagsInput::on_edit`].
    pub fn on_add<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f: Rc<dyn Fn(&mut S, &str, &mut Tx)> = Rc::new(f);
        if let Some(slot) = &self.add_list
            && let Some(list) = slot.downcast_ref::<AddList<S>>() {
                list.borrow_mut().push(f.clone());
            }
        let f2 = f.clone();
        self.on_add_factory = Some(factory(move |s, tag, tx| f2(s, tag, tx)));
        self
    }

    /// Called with a tag when its remove button is pressed (or Backspace removes the last one).
    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f: Rc<dyn Fn(&mut S, &str, &mut Tx)> = Rc::new(f);
        if let Some(slot) = &self.remove_list
            && let Some(list) = slot.downcast_ref::<RemoveList<S>>() {
                list.borrow_mut().push(f.clone());
            }
        let f2 = f.clone();
        self.on_remove_factory = Some(factory(move |s, tag, tx| f2(s, tag, tx)));
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let height = t.field_height(self.size);
        let px = t.field_padding_x(self.size);
        let lit = self.invalid && !self.disabled;
        let full = self.max.is_some_and(|max| self.tags.len() >= max);
        let style = match self.size {
            ControlSize::Mini | ControlSize::Small => t.typography.small,
            _ => t.typography.ui,
        };
        let placeholder = self.placeholder.unwrap_or_else(|| t.labels.add.clone());
        let ink = if self.disabled { c.text_disabled } else if lit { c.danger.fg } else { c.text };
        let raw = text_input(self.edit, style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(72.0)
            .color(ink)
            .placeholder(placeholder.clone(), if lit { c.danger.fg } else { c.text_subtle })
            .caret(ink, c.selection);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .placeholder_text(placeholder)
            .description_opt(self.description.clone())
            .error_opt(self.error.clone())
            .invalid(self.invalid)
            .read_only(self.read_only)
            .disabled(self.disabled || full)
            .with_edits(self.edits)
            .build();

        let mut box_el = TextField::textbox_container(row())
            .key("field")
            .w_full()
            .flex_wrap()
            .min_h(height)
            .px(px)
            .py(4.0)
            .gap(icon_gap(self.size))
            .items_center()
            .radius(t.control_radius(self.size))
            .fill(c.surface)
            .border(1.0, if lit { c.danger.solid } else if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(1.0, -1.0, if lit { c.danger.fg } else { c.border_focus });
        if !self.disabled && !lit {
            box_el = box_el.hover_border(c.border_strong);
        }
        box_el = crate::style::hover_motion(box_el);

        let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for tag in self.tags.iter() {
            let count = seen.entry(tag.as_str()).or_insert(0);
            let slug = key_slug(tag);
            let suffix = if *count == 0 { slug } else { format!("{slug}-{}", *count) };
            *count += 1;
            let mut chip = row()
                .key(format!("{}-tag-{suffix}", self.key))
                .h((height - 10.0).max(18.0))
                .pl(8.0)
                .pr(if self.on_remove_factory.is_some() && !self.disabled { 3.0 } else { 8.0 })
                .gap(4.0)
                .items_center()
                .radius(t.radius.sm)
                .fill(c.accent_soft)
                .child(text(tag.clone()).font(t.typography.small).color(c.text_accent));
            if let Some(factory) = &self.on_remove_factory
                && !self.disabled {
                    let mut acts = Acts::new();
                    acts.press_handler(factory(tag.clone()));
                    let side = 16.0;
                    let x: &'static Icon = &rune_icons::X;
                    let button = row()
                        .key(format!("{}-remove-{suffix}", self.key))
                        .role("button")
                        .label(format!("{} {tag}", t.labels.remove))
                        .size(side, side)
                        .center()
                        .radius(t.radius.xs)
                        .hover_fill(c.accent_soft_hover)
                        .child(glyph(x, 10.0, c.text_accent));
                    chip = chip.child(acts.apply(button.focusable(true).press_on_return(), true));
                }
            box_el = box_el.child(chip);
        }

        box_el = box_el.child(el().grow(1.0).min_w(72.0).child(field));

        if let Some(max) = self.max {
            box_el = box_el.child(
                text(format!("{}/{}", self.tags.len(), max))
                    .key(format!("{}-count", self.key))
                    .font(t.typography.caption)
                    .color(if full { c.warning.fg } else { c.text_subtle }),
            );
        }

        let mut root = col().key(self.key.clone()).w_full().gap(0.0);
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        root = root.child(box_el);
        if let Some(error) = self.error.as_ref().filter(|e| !e.is_empty()) {
            root = root.child(
                text(error.clone())
                    .key("error")
                    .font(t.typography.small)
                    .color(if self.disabled { c.text_disabled } else { c.danger.fg })
                    .wrap()
                    .w_full()
                    .pt(4.0)
                    .live_region(rune::LiveRegion::Assertive),
            );
        } else if full {
            root = root.child(
                text(t.labels.max_items.replace("{n}", &self.max.unwrap_or(0).to_string()))
                    .key("hint")
                    .font(t.typography.caption)
                    .color(c.text_subtle)
                    .pt(4.0),
            );
        }
        if self.disabled {
            root = root.opacity(0.72);
        }
        root
    }
}
