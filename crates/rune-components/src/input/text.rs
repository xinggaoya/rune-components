//! Single-line and multi-line text fields.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use rune::{El, Icon, TextEdit, TextStyle, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

use crate::style::{copy_button, glyph, icon_gap};

type ChangeList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &mut Tx)>>>>;

fn listener_list<S: 'static>(slot: &Option<Rc<dyn Any>>) -> ChangeList<S> {
    match slot {
        Some(slot) => slot.downcast_ref::<ChangeList<S>>().cloned().unwrap_or_else(|| Rc::new(RefCell::new(Vec::new()))),
        None => Rc::new(RefCell::new(Vec::new())),
    }
}

fn register_change<S: 'static>(slot: &mut Option<Rc<dyn Any>>, f: Rc<dyn Fn(&mut S, &mut Tx)>) {
    if slot.is_none() {
        *slot = Some(Rc::new(RefCell::new(Vec::<Rc<dyn Fn(&mut S, &mut Tx)>>::new())));
    }
    if let Some(list) = slot.as_ref().and_then(|slot| slot.downcast_ref::<ChangeList<S>>()) {
        list.borrow_mut().push(f);
    }
}

enum Leading {
    Icon(&'static Icon),
    El(El),
}

fn field_style(t: &Theme, size: ControlSize) -> TextStyle {
    match size {
        ControlSize::Mini | ControlSize::Small => t.typography.small,
        ControlSize::Regular => t.typography.ui,
        ControlSize::Large => t.typography.body,
        ControlSize::ExtraLarge => t.typography.body,
    }
}

/// Single-line text input bound to a [`TextEdit`] in application state.
///
/// ```ignore
/// TextInput::new(&s.email)
///     .label("Email")
///     .placeholder("name@example.com")
///     .leading_icon(&icons::MAIL)
///     .clearable()
///     .on_edit(|s: &mut App| &mut s.email)
///     .on_submit(|s: &mut App, tx: &mut Tx| s.submit(tx))
///     .build(&theme)
/// ```
pub struct TextInput<'a> {
    edit: &'a TextEdit,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    placeholder: String,
    size: ControlSize,
    width: Option<f32>,
    leading: Option<Leading>,
    trailing: Option<El>,
    clearable: bool,
    clear_label: Option<String>,
    copyable: bool,
    copy_label: Option<String>,
    on_copy: Option<TxHandler>,
    show_count: bool,
    max_len: Option<usize>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    secure: bool,
    style: Option<TextStyle>,
    key: Option<String>,
    root_key: Rc<RefCell<String>>,
    edits: EditActs,
    clear_act: Option<TxHandler>,
    change_list: Option<Rc<dyn Any>>,
}

impl<'a> TextInput<'a> {
    pub fn new(edit: &'a TextEdit) -> Self {
        Self {
            edit,
            label: None,
            description: None,
            error: None,
            placeholder: String::new(),
            size: ControlSize::Regular,
            width: None,
            leading: None,
            trailing: None,
            clearable: false,
            clear_label: None,
            copyable: false,
            copy_label: None,
            on_copy: None,
            show_count: false,
            max_len: None,
            invalid: false,
            disabled: false,
            read_only: false,
            required: false,
            secure: false,
            style: None,
            key: None,
            root_key: Rc::new(RefCell::new("text-input".to_owned())),
            edits: EditActs::new(),
            clear_act: None,
            change_list: None,
        }
    }

    /// Accessible name of the editor. Visible labels are provided by `FormItem`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Help text exposed as the accessible description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Validation message; also marks the field invalid if it is non-empty.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        if !error.is_empty() {
            self.invalid = true;
        }
        self.error = Some(error);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Fixed width in points; unset or `None` fills the parent.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Leading icon.
    pub fn leading_icon(mut self, icon: &'static Icon) -> Self {
        self.leading = Some(Leading::Icon(icon));
        self
    }

    /// Leading accessory element (prefix text, badge…).
    pub fn leading(mut self, leading: El) -> Self {
        self.leading = Some(Leading::El(leading));
        self
    }

    /// Trailing accessory element.
    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    /// Shows a clear button while the field has text; requires [`TextInput::on_edit`].
    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    /// Accessible name of the clear button; defaults to `theme.labels.clear`.
    pub fn clear_label(mut self, label: impl Into<String>) -> Self {
        self.clear_label = Some(label.into());
        self
    }

    /// Shows a copy button while the field has text; copies the value and briefly shows a check.
    pub fn copyable(mut self) -> Self {
        self.copyable = true;
        self
    }

    /// Accessible name of the copy button; defaults to `theme.labels.copy`.
    pub fn copy_label(mut self, label: impl Into<String>) -> Self {
        self.copy_label = Some(label.into());
        self
    }

    /// Called after the copy button wrote the value to the clipboard.
    pub fn on_copy<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.copyable = true;
        self.on_copy = Some(TxHandler::new(f));
        self
    }

    /// Shows a character counter at the trailing edge.
    pub fn show_count(mut self) -> Self {
        self.show_count = true;
        self
    }

    /// Maximum number of characters accepted by the editor.
    pub fn max_len(mut self, max_len: usize) -> Self {
        self.max_len = Some(max_len);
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

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Masks the value (password field).
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = secure;
        self
    }

    /// Overrides the text style.
    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        *self.root_key.borrow_mut() = key.clone();
        self.key = Some(key);
        self
    }

    /// Binds the editor to a `TextEdit` in application state. Also powers the clear button.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = f.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        let clear = f.clone();
        let changes = listener_list::<S>(&self.change_list);
        self.change_list = Some(changes.clone());
        let root_key = self.root_key.clone();
        self.clear_act = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            clear(s).clear();
            let scope = root_key.borrow().clone();
            tx.focus_in(scope, "input", false);
            for listener in changes.borrow().clone() {
                listener(s, tx);
            }
            tx.instant();
        }));
        self
    }

    /// Called on Return while the editor is focused.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    /// Called after every edit (including clearing through the clear button).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let listener: Rc<dyn Fn(&mut S, &mut Tx)> = Rc::new(f);
        register_change(&mut self.change_list, listener.clone());
        self.edits.change(move |s: &mut S, tx: &mut Tx| listener(s, tx));
        self
    }

    /// Called when the editor loses focus (including window deactivation).
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    /// Intercepts key-down events on the inner editor; return `true` to consume the key.
    pub fn on_key<S: 'static>(mut self, f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static) -> Self {
        self.edits.key(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        *self.root_key.borrow_mut() = self.key.clone().unwrap_or_else(|| "text-input".to_owned());
        let height = t.field_height(self.size);
        let radius = t.control_radius(self.size);
        let px = t.field_padding_x(self.size);
        let style = self.style.unwrap_or_else(|| field_style(t, self.size));
        let lit = self.invalid && !self.disabled;
        let ink = if self.disabled { c.text_disabled } else if lit { c.danger.fg } else { c.text };
        let hint = if lit { c.danger.fg } else { c.text_subtle };

        let mut raw = text_input(self.edit, style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(ink)
            .placeholder(self.placeholder.clone(), hint)
            .caret(ink, c.selection);
        if let Some(max_len) = self.max_len {
            raw = raw.max_len(max_len);
        }
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .placeholder_text(self.placeholder.clone())
            .description_opt(self.description.clone())
            .error_opt(self.error.clone())
            .invalid(self.invalid)
            .read_only(self.read_only)
            .required_opt(self.required.then_some(true))
            .disabled(self.disabled)
            .secure(self.secure)
            .with_edits(self.edits)
            .build();

        let has_leading = self.leading.is_some();
        let mut value = row().key("value").grow(1.0).min_w(0.0).items_center().gap(icon_gap(self.size));
        match self.leading {
            Some(Leading::Icon(icon)) => {
                value = value.child(el().pl(px).center_y().a11y_hidden().child(glyph(icon, t.icon_size(self.size), if self.disabled { c.text_disabled } else { c.text_subtle })));
            }
            Some(Leading::El(leading_el)) => {
                value = value.child(el().pl(px).center_y().child(leading_el));
            }
            None => {}
        }
        let pad_left = if has_leading { 0.0 } else { px };
        value = value.child(el().pl(pad_left).grow(1.0).min_w(0.0).child(field));

        let ring_color = if lit { c.danger.fg } else { c.border_focus };
        let mut box_el = TextField::textbox_container(row())
            .key("field")
            .h(height)
            .pr(px)
            .gap(4.0)
            .items_center()
            .radius(radius)
            .fill(t.colors.surface)
            .border(1.0, if lit { c.danger.solid } else if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(1.0, -1.0, ring_color);
        if !self.disabled && !lit {
            box_el = box_el.hover_border(c.border_strong);
        }
        box_el = box_el.child(value);

        let has_trailing = self.trailing.is_some();
        let mut trailing = row().key("trailing").gap(4.0).items_center();
        if self.show_count {
            let count = self.edit.text.chars().count();
            let label = match self.max_len {
                Some(max) => format!("{count}/{max}"),
                None => format!("{count}"),
            };
            trailing = trailing.child(text(label).font(t.typography.caption).color(c.text_subtle));
        }
        if self.copyable && !self.disabled && !self.edit.text.is_empty() {
            let label = self.copy_label.clone().unwrap_or_else(|| t.labels.copy.clone());
            let side = (height - 8.0).max(16.0);
            let button = copy_button(t, self.edit.text.clone(), label, side, (side * 0.6).clamp(10.0, 14.0), self.on_copy.clone());
            trailing = trailing.child(button.key("copy"));
        }
        if let Some(el) = self.trailing {
            trailing = trailing.child(el);
        }
        let over_limit = self.max_len.is_some_and(|max| self.edit.text.chars().count() > max);
        if self.clearable && !self.disabled && !self.read_only && !self.edit.text.is_empty() {
            if let Some(clear) = &self.clear_act {
                let label = self.clear_label.clone().unwrap_or_else(|| t.labels.clear.clone());
                let side = (height - 8.0).max(16.0);
                let button = row()
                    .key("clear")
                    .role("button")
                    .label(label)
                    .size(side, side)
                    .center()
                    .radius(t.radius.sm)
                    .hover_fill(c.surface_hover)
                    .press_fill(c.surface_active)
                    .child(glyph(&rune_icons::X, 12.0, c.text_muted));
                let mut acts = Acts::new();
                acts.press_handler(clear.clone());
                trailing = trailing.child(acts.apply(button.focusable(true).press_on_return(), true));
            }
        }
        if self.show_count || has_trailing || !trailing.children.is_empty() {
            box_el = box_el.child(trailing);
        }

        let mut root = col().key("text-input").w_full().gap(0.0);
        match self.width {
            Some(w) => root = root.w(w),
            None => root = root.w_full(),
        }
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
        } else if over_limit {
            root = root.child(
                text(format!("{} / {}", self.edit.text.chars().count(), self.max_len.unwrap_or(0)))
                    .key("over-limit")
                    .font(t.typography.caption)
                    .color(c.danger.fg)
                    .w_full()
                    .pt(4.0)
                    .live_region(rune::LiveRegion::Polite),
            );
        }
        if self.disabled {
            root = root.opacity(0.72);
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}

/// Multi-line text area bound to a [`TextEdit`]. Grows with its content up to `rows` / `max_rows`.
pub struct TextArea<'a> {
    edit: &'a TextEdit,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    placeholder: String,
    rows: usize,
    max_rows: Option<usize>,
    width: Option<f32>,
    show_count: bool,
    max_len: Option<usize>,
    copyable: bool,
    copy_label: Option<String>,
    on_copy: Option<TxHandler>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    style: Option<TextStyle>,
    key: Option<String>,
    edits: EditActs,
}

impl<'a> TextArea<'a> {
    pub fn new(edit: &'a TextEdit) -> Self {
        Self {
            edit,
            label: None,
            description: None,
            error: None,
            placeholder: String::new(),
            rows: 3,
            max_rows: None,
            width: None,
            show_count: false,
            max_len: None,
            copyable: false,
            copy_label: None,
            on_copy: None,
            invalid: false,
            disabled: false,
            read_only: false,
            required: false,
            style: None,
            key: None,
            edits: EditActs::new(),
        }
    }

    /// Accessible name of the editor.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Validation message; also marks the field invalid if non-empty.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        if !error.is_empty() {
            self.invalid = true;
        }
        self.error = Some(error);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Visible line count (default 3).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Caps growth; content beyond this scrolls inside the field.
    pub fn max_rows(mut self, max_rows: usize) -> Self {
        self.max_rows = Some(max_rows.max(1));
        self
    }

    /// Fixed width in points; unset or `None` fills the parent.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Shows a character counter below the field (with `max_len` as `count / max`).
    pub fn show_count(mut self) -> Self {
        self.show_count = true;
        self
    }

    /// Maximum number of characters accepted by the editor.
    pub fn max_len(mut self, max_len: usize) -> Self {
        self.max_len = Some(max_len);
        self
    }

    /// Shows a copy button in the field's trailing corner while it has text.
    pub fn copyable(mut self) -> Self {
        self.copyable = true;
        self
    }

    /// Accessible name of the copy button; defaults to `theme.labels.copy`.
    pub fn copy_label(mut self, label: impl Into<String>) -> Self {
        self.copy_label = Some(label.into());
        self
    }

    /// Called after the copy button wrote the value to the clipboard.
    pub fn on_copy<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.copyable = true;
        self.on_copy = Some(TxHandler::new(f));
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

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    /// Called on Ctrl/Cmd+Return (plain Return inserts a newline).
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let style = self.style.unwrap_or(t.typography.body);
        let line_h = style.line_px();
        let px = 12.0;
        let py = 8.0;
        let min_h = self.rows as f32 * line_h + py * 2.0;
        let lit = self.invalid && !self.disabled;
        let ink = if self.disabled { c.text_disabled } else if lit { c.danger.fg } else { c.text };
        let hint = if lit { c.danger.fg } else { c.text_subtle };

        let mut raw = text_input(self.edit, style)
            .key("input")
            .w_full()
            .color(ink)
            .placeholder(self.placeholder.clone(), hint)
            .caret(ink, c.selection)
            .wrap();
        if let Some(max_len) = self.max_len {
            raw = raw.max_len(max_len);
        }
        let field = TextField::wrap(raw)
        .multiline(true)
        .return_inserts_newline(true)
        .label_opt(self.label)
        .placeholder_text(self.placeholder)
        .description_opt(self.description)
        .error_opt(self.error.clone())
        .invalid(self.invalid)
        .read_only(self.read_only)
        .required_opt(self.required.then_some(true))
        .disabled(self.disabled)
        .with_edits(self.edits)
        .build();

        let mut area = TextField::textbox_container(col())
            .key("field")
            .w_full()
            .px(px)
            .py(py)
            .min_h(min_h)
            .radius(t.radius.lg)
            .fill(t.colors.surface)
            .border(1.0, if lit { c.danger.solid } else if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(1.0, -1.0, if lit { c.danger.fg } else { c.border_focus });
        if !self.disabled && !lit {
            area = area.hover_border(c.border_strong);
        }
        if let Some(max_rows) = self.max_rows {
            let max_h = max_rows as f32 * line_h + py * 2.0;
            area = area.max_h(max_h).scroll(rune::ScrollSpec { stick_bottom: false });
        }
        area = area.child(field);
        if self.copyable && !self.disabled && !self.edit.text.is_empty() {
            let label = self.copy_label.clone().unwrap_or_else(|| t.labels.copy.clone());
            let button = copy_button(t, self.edit.text.clone(), label, 22.0, 12.0, self.on_copy.clone()).key("copy");
            area = area.child(el().pin(None, Some(6.0), Some(6.0), None).child(button));
        }

        let count = self.edit.text.chars().count();
        let over_limit = self.max_len.is_some_and(|max| count > max);
        let footer = if self.error.as_ref().is_some_and(|e| !e.is_empty()) || self.show_count {
            let mut footer = row().key("footer").w_full().items_start().gap(8.0).pt(4.0);
            if let Some(error) = self.error.as_ref().filter(|e| !e.is_empty()) {
                footer = footer.child(
                    text(error.clone())
                        .key("error")
                        .font(t.typography.small)
                        .color(if self.disabled { c.text_disabled } else { c.danger.fg })
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0)
                        .live_region(rune::LiveRegion::Assertive),
                );
            } else {
                footer = footer.child(el().grow(1.0));
            }
            if self.show_count {
                let label = match self.max_len {
                    Some(max) => format!("{count}/{max}"),
                    None => format!("{count}"),
                };
                footer = footer.child(
                    text(label)
                        .key("count")
                        .font(t.typography.caption)
                        .color(if over_limit { c.danger.fg } else { c.text_subtle })
                        .min_w(0.0)
                        .shrink(),
                );
            }
            Some(footer)
        } else {
            None
        };

        let mut root = col().key("text-area").w_full().gap(0.0);
        match self.width {
            Some(w) => root = root.w(w),
            None => root = root.w_full(),
        }
        root = root.child(area);
        if let Some(footer) = footer {
            root = root.child(footer);
        }
        if self.disabled {
            root = root.opacity(0.72);
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}

/// Password field: a secure [`TextInput`] with a visibility toggle and an optional strength meter.
///
/// ```ignore
/// PasswordInput::new(&s.password)
///     .label("Password")
///     .visible(s.password_visible)
///     .on_toggle(|s: &mut App| s.password_visible = !s.password_visible)
///     .show_strength(true)
///     .on_edit(|s: &mut App| &mut s.password)
///     .build(&theme)
/// ```
pub struct PasswordInput<'a> {
    edit: &'a TextEdit,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    placeholder: String,
    size: ControlSize,
    width: Option<f32>,
    visible: bool,
    show_toggle: bool,
    show_strength: bool,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    key: Option<String>,
    toggle_act: Option<TxHandler>,
    edits: EditActs,
    clear_act: Option<TxHandler>,
}

impl<'a> PasswordInput<'a> {
    pub fn new(edit: &'a TextEdit) -> Self {
        Self {
            edit,
            label: None,
            description: None,
            error: None,
            placeholder: String::new(),
            size: ControlSize::Regular,
            width: None,
            visible: false,
            show_toggle: true,
            show_strength: false,
            invalid: false,
            disabled: false,
            read_only: false,
            required: false,
            key: None,
            toggle_act: None,
            edits: EditActs::new(),
            clear_act: None,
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

    /// Validation message; also marks the field invalid if non-empty.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        if !error.is_empty() {
            self.invalid = true;
        }
        self.error = Some(error);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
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

    /// Whether the password is shown as plain text.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Shows the eye toggle button (default `true`).
    pub fn show_toggle(mut self, show: bool) -> Self {
        self.show_toggle = show;
        self
    }

    /// Shows a four-segment strength meter below the field.
    pub fn show_strength(mut self, show: bool) -> Self {
        self.show_strength = show;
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

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Called when the eye button is pressed (toggle [`PasswordInput::visible`] in app state).
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.show_toggle = true;
        self.toggle_act = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    /// Binds the editor to a `TextEdit` in application state.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = f.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        self.clear_act = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            f(s).clear();
            tx.instant();
        }));
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.change(f);
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    pub fn on_key<S: 'static>(mut self, f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static) -> Self {
        self.edits.key(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let key = self.key.clone().unwrap_or_else(|| "password-input".to_owned());
        let trailing = if self.show_toggle && !self.disabled {
            let (icon_static, label) = if self.visible {
                (&rune_icons::EYE_OFF, t.labels.hide_password.clone())
            } else {
                (&rune_icons::EYE, t.labels.show_password.clone())
            };
            let side = (t.field_height(self.size) - 8.0).max(16.0);
            let button = row()
                .role("button")
                .label(label)
                .size(side, side)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .press_fill(c.surface_active)
                .child(glyph(icon_static, (side * 0.62).clamp(11.0, 15.0), c.text_muted));
            let mut acts = Acts::new();
            if let Some(toggle) = &self.toggle_act {
                acts.press_handler(toggle.clone());
            }
            acts.apply(button.focusable(self.toggle_act.is_some()).press_on_return(), self.toggle_act.is_some()).key("toggle")
        } else {
            el()
        };
        let input = TextInput {
            edit: self.edit,
            label: self.label,
            description: self.description,
            error: self.error.clone(),
            placeholder: self.placeholder,
            size: self.size,
            width: self.width,
            leading: None,
            trailing: Some(trailing),
            clearable: false,
            clear_label: None,
            copyable: false,
            copy_label: None,
            on_copy: None,
            show_count: false,
            max_len: None,
            invalid: self.invalid,
            disabled: self.disabled,
            read_only: self.read_only,
            required: self.required,
            secure: !self.visible,
            style: None,
            key: None,
            root_key: Rc::new(RefCell::new("password-input".to_owned())),
            edits: self.edits,
            clear_act: self.clear_act,
            change_list: None,
        };
        let field = input.build(t);
        if !self.show_strength {
            return field.key(key);
        }
        let (score, label, color) = password_strength(&self.edit.text, t);
        let mut meter = row().key("strength").w_full().gap(6.0).items_center();
        for i in 1..=4u8 {
            let on = i <= score;
            meter = meter.child(el().h(4.0).grow(1.0).radius(t.radius.xs).fill(if on { color } else { c.surface_sunken }).a11y_hidden());
        }
        meter = meter.child(
            text(label.clone())
                .font(t.typography.caption)
                .color(if score == 0 { c.text_subtle } else { color })
                .min_w(44.0),
        );
        let mut root = col().key(key).w_full().gap(8.0).child(field);
        root = root.child(meter.live_region(rune::LiveRegion::Polite).label(format!("Password strength: {label}")));
        root
    }
}

/// Scores a password 0..=4 with a label and tone colour.
fn password_strength(text: &str, t: &Theme) -> (u8, String, rune::Color) {
    let c = &t.colors;
    if text.is_empty() {
        return (0, String::new(), c.text_subtle);
    }
    let mut score = 0u8;
    if text.chars().count() >= 8 {
        score += 1;
    }
    let has_lower = text.chars().any(|ch| ch.is_lowercase());
    let has_upper = text.chars().any(|ch| ch.is_uppercase());
    let has_digit = text.chars().any(|ch| ch.is_ascii_digit());
    let has_symbol = text.chars().any(|ch| !ch.is_alphanumeric() && !ch.is_whitespace());
    if has_lower && has_upper {
        score += 1;
    }
    if has_digit {
        score += 1;
    }
    if has_symbol || text.chars().count() >= 14 {
        score += 1;
    }
    let score = score.clamp(1, 4);
    match score {
        1 => (1, t.labels.strength_weak.clone(), c.danger.solid),
        2 => (2, t.labels.strength_fair.clone(), c.warning.solid),
        3 => (3, t.labels.strength_good.clone(), c.info.solid),
        _ => (4, t.labels.strength_strong.clone(), c.success.solid),
    }
}

/// Search field: a [`TextInput`] with a leading search glyph, a clear button and an optional
/// shortcut hint.
///
/// ```ignore
/// SearchInput::new(&s.query)
///     .placeholder("Search members…")
///     .shortcut("cmd+k")
///     .on_edit(|s: &mut App| &mut s.query)
///     .on_submit(|s: &mut App, _: &mut Tx| s.search())
///     .build(&theme)
/// ```
pub struct SearchInput<'a> {
    edit: &'a TextEdit,
    label: Option<String>,
    description: Option<String>,
    placeholder: Option<String>,
    size: ControlSize,
    width: Option<f32>,
    shortcut: Option<String>,
    disabled: bool,
    read_only: bool,
    key: Option<String>,
    root_key: Rc<RefCell<String>>,
    edits: EditActs,
    clear_act: Option<TxHandler>,
    change_list: Option<Rc<dyn Any>>,
}

impl<'a> SearchInput<'a> {
    pub fn new(edit: &'a TextEdit) -> Self {
        Self {
            edit,
            label: None,
            description: None,
            placeholder: None,
            size: ControlSize::Regular,
            width: None,
            shortcut: None,
            disabled: false,
            read_only: false,
            key: None,
            root_key: Rc::new(RefCell::new("search-input".to_owned())),
            edits: EditActs::new(),
            clear_act: None,
            change_list: None,
        }
    }

    /// Accessible name of the search box (defaults to `theme.labels.search`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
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

    /// Accelerator hint shown at the trailing edge, e.g. `"cmd+k"`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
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

    pub fn key(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        *self.root_key.borrow_mut() = key.clone();
        self.key = Some(key);
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = f.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        let changes = listener_list::<S>(&self.change_list);
        self.change_list = Some(changes.clone());
        let root_key = self.root_key.clone();
        self.clear_act = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            f(s).clear();
            let scope = root_key.borrow().clone();
            tx.focus_in(scope, "input", false);
            for listener in changes.borrow().clone() {
                listener(s, tx);
            }
            tx.instant();
        }));
        self
    }

    /// Called on Return while the search box is focused.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let listener: Rc<dyn Fn(&mut S, &mut Tx)> = Rc::new(f);
        register_change(&mut self.change_list, listener.clone());
        self.edits.change(move |s: &mut S, tx: &mut Tx| listener(s, tx));
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    pub fn on_key<S: 'static>(mut self, f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static) -> Self {
        self.edits.key(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let key = self.key.unwrap_or_else(|| "search-input".to_owned());
        let trailing = self.shortcut.as_ref().map(|shortcut| {
            let hint = rune_headless::format_shortcut(shortcut);
            let side = t.field_height(self.size);
            row()
                .key("shortcut")
                .h((side - 10.0).max(16.0))
                .px(6.0)
                .center()
                .radius(t.radius.xs)
                .fill(c.surface_sunken)
                .border(1.0, c.border_subtle)
                .a11y_hidden()
                .child(text(hint).font(t.typography.caption).color(c.text_subtle))
        });
        let input = TextInput {
            edit: self.edit,
            label: Some(self.label.unwrap_or_else(|| t.labels.search.clone())),
            description: self.description,
            error: None,
            placeholder: self.placeholder.unwrap_or_else(|| t.labels.search_placeholder.clone()),
            size: self.size,
            width: self.width,
            leading: Some(Leading::Icon(&rune_icons::SEARCH)),
            trailing,
            clearable: true,
            clear_label: None,
            copyable: false,
            copy_label: None,
            on_copy: None,
            show_count: false,
            max_len: None,
            invalid: false,
            disabled: self.disabled,
            read_only: self.read_only,
            required: false,
            secure: false,
            style: None,
            key: None,
            root_key: Rc::new(RefCell::new(key.clone())),
            edits: self.edits,
            clear_act: self.clear_act,
            change_list: None,
        };
        input.build(t).key(key)
    }
}
