
use super::*;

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
    pub(super) edit: &'a TextEdit,
    pub(super) label: Option<String>,
    pub(super) description: Option<String>,
    pub(super) error: Option<String>,
    pub(super) placeholder: String,
    pub(super) size: ControlSize,
    pub(super) width: Option<f32>,
    pub(super) visible: bool,
    pub(super) show_toggle: bool,
    pub(super) show_strength: bool,
    pub(super) invalid: bool,
    pub(super) disabled: bool,
    pub(super) read_only: bool,
    pub(super) required: bool,
    pub(super) key: Option<String>,
    pub(super) toggle_act: Option<TxHandler>,
    pub(super) edits: EditActs,
    pub(super) clear_act: Option<TxHandler>,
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
        root = root.child(meter.live_region(rune::LiveRegion::Polite).label(fill_template(&t.labels.password_strength, &[("{label}", &label)])));
        root
    }
}
