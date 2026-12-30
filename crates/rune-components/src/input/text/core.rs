
use super::*;

pub(super) type ChangeList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &mut Tx)>>>>;

pub(super) fn listener_list<S: 'static>(slot: &Option<Rc<dyn Any>>) -> ChangeList<S> {
    match slot {
        Some(slot) => slot.downcast_ref::<ChangeList<S>>().cloned().unwrap_or_else(|| Rc::new(RefCell::new(Vec::new()))),
        None => Rc::new(RefCell::new(Vec::new())),
    }
}

pub(super) fn register_change<S: 'static>(slot: &mut Option<Rc<dyn Any>>, f: Rc<dyn Fn(&mut S, &mut Tx)>) {
    if slot.is_none() {
        *slot = Some(Rc::new(RefCell::new(Vec::<Rc<dyn Fn(&mut S, &mut Tx)>>::new())));
    }
    if let Some(list) = slot.as_ref().and_then(|slot| slot.downcast_ref::<ChangeList<S>>()) {
        list.borrow_mut().push(f);
    }
}

pub(super) enum Leading {
    Icon(&'static Icon),
    El(El),
}

pub(super) fn field_style(t: &Theme, size: ControlSize) -> TextStyle {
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
    pub(super) edit: &'a TextEdit,
    pub(super) label: Option<String>,
    pub(super) description: Option<String>,
    pub(super) error: Option<String>,
    pub(super) placeholder: String,
    pub(super) size: ControlSize,
    pub(super) width: Option<f32>,
    pub(super) leading: Option<Leading>,
    pub(super) trailing: Option<El>,
    pub(super) clearable: bool,
    pub(super) clear_label: Option<String>,
    pub(super) copyable: bool,
    pub(super) copy_label: Option<String>,
    pub(super) on_copy: Option<TxHandler>,
    pub(super) show_count: bool,
    pub(super) max_len: Option<usize>,
    pub(super) invalid: bool,
    pub(super) disabled: bool,
    pub(super) read_only: bool,
    pub(super) required: bool,
    pub(super) secure: bool,
    pub(super) style: Option<TextStyle>,
    pub(super) key: Option<String>,
    pub(super) root_key: Rc<RefCell<String>>,
    pub(super) edits: EditActs,
    pub(super) clear_act: Option<TxHandler>,
    pub(super) change_list: Option<Rc<dyn Any>>,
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
        box_el = crate::style::hover_motion(box_el);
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
        if self.clearable && !self.disabled && !self.read_only && !self.edit.text.is_empty()
            && let Some(clear) = &self.clear_act {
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
