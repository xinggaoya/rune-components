
use super::*;

pub(super) type ChangeList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &str, &mut Tx)>>>>;
pub(super) type CompleteList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &str, &mut Tx)>>>>;

/// One-time code input: a single draft editor rendered as `length` character boxes.
///
/// ```ignore
/// OTPInput::new("verify", &s.otp, 6)
///     .label("Verification code")
///     .on_edit(|s: &mut App| &mut s.otp)
///     .on_complete(|s: &mut App, code, _: &mut Tx| s.verify(code))
///     .build(&theme)
/// ```
pub struct OTPInput<'a> {
    pub(super) key: String,
    pub(super) edit: &'a TextEdit,
    pub(super) length: usize,
    pub(super) label: Option<String>,
    pub(super) description: Option<String>,
    pub(super) error: Option<String>,
    pub(super) numeric: Rc<Cell<bool>>,
    pub(super) masked: bool,
    pub(super) size: f32,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) edits: EditActs,
    pub(super) change_list: Option<Rc<dyn Any>>,
    pub(super) complete_list: Option<Rc<dyn Any>>,
}

impl<'a> OTPInput<'a> {
    /// `length` boxes (clamped to 2..=10).
    pub fn new(key: impl Into<String>, edit: &'a TextEdit, length: usize) -> Self {
        Self {
            key: key.into(),
            edit,
            length: length.clamp(2, 10),
            label: None,
            description: None,
            error: None,
            numeric: Rc::new(Cell::new(true)),
            masked: false,
            size: 44.0,
            disabled: false,
            invalid: false,
            edits: EditActs::new(),
            change_list: None,
            complete_list: None,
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

    /// Accept digits only (default `true`); `false` accepts letters and digits.
    pub fn numeric(self, numeric: bool) -> Self {
        self.numeric.set(numeric);
        self
    }

    /// Masks entered characters as dots.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Box edge length in points (default 44).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(28.0, 72.0);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Binds and sanitizes the draft editor (invalid characters are dropped, extra characters
    /// truncated to `length`).
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let format: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = format.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        let numeric = self.numeric.clone();
        let length = self.length;
        let changes: ChangeList<S> = Rc::new(RefCell::new(Vec::new()));
        let completes: CompleteList<S> = Rc::new(RefCell::new(Vec::new()));
        self.change_list = Some(changes.clone());
        self.complete_list = Some(completes.clone());
        self.edits.change(move |s: &mut S, tx: &mut Tx| {
            let raw = format(s).text.clone();
            let cleaned: String = raw
                .chars()
                .filter(|ch| if numeric.get() { ch.is_ascii_digit() } else { ch.is_ascii_alphanumeric() })
                .take(length)
                .collect();
            if cleaned != raw {
                format(s).replace_text(cleaned.clone());
                tx.instant();
            }
            for listener in changes.borrow().clone() {
                listener(s, &cleaned, tx);
            }
            if cleaned.chars().count() == length {
                for listener in completes.borrow().clone() {
                    listener(s, &cleaned, tx);
                }
            }
        });
        self
    }

    /// Called after every edit with the sanitized code.
    pub fn on_change<S: 'static>(self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        if let Some(slot) = &self.change_list
            && let Some(list) = slot.downcast_ref::<ChangeList<S>>() {
                list.borrow_mut().push(Rc::new(f));
            }
        self
    }

    /// Called once the code reaches `length` characters. Call after [`OTPInput::on_edit`].
    pub fn on_complete<S: 'static>(self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        if let Some(slot) = &self.complete_list
            && let Some(list) = slot.downcast_ref::<CompleteList<S>>() {
                list.borrow_mut().push(Rc::new(f));
            }
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let chars: Vec<char> = self.edit.text.chars().collect();
        let active_index = chars.len().min(self.length - 1);
        let lit = self.invalid && !self.disabled;
        let raw = text_input(self.edit, t.typography.ui)
            .key("input")
            .w_full()
            .h(self.size)
            .color(Color::TRANSPARENT)
            .placeholder("", Color::TRANSPARENT)
            .caret(Color::TRANSPARENT, Color::TRANSPARENT);
        let field = TextField::wrap(raw)
            .single_line()
            .label_opt(self.label.clone())
            .description_opt(self.description.clone())
            .error_opt(self.error.clone())
            .invalid(self.invalid)
            .disabled(self.disabled)
            .with_edits(self.edits)
            .build();
        let mut boxes = row().key(format!("{}-boxes", self.key)).gap(8.0).items_center().justify_center();
        for i in 0..self.length {
            let filled = chars.get(i).copied();
            let active = i == active_index && chars.len() < self.length;
            let shown = match filled {
                Some(_) if self.masked => "•".to_owned(),
                Some(ch) => ch.to_string(),
                None => String::new(),
            };
            boxes = boxes.child(
                el()
                    .key(format!("{}-box-{i}", self.key))
                    .size(self.size, self.size)
                    .center()
                    .radius(t.radius.md)
                    .fill(if self.disabled { c.surface_disabled } else { c.surface })
                    .border(
                        if active { 2.0 } else { 1.0 },
                        if lit {
                            c.danger.solid
                        } else if active {
                            c.border_focus
                        } else if filled.is_some() {
                            c.border_strong
                        } else {
                            c.border
                        },
                    )
                    .a11y_hidden()
                    .child(
                        text(shown)
                            .font(rune::TextStyle::new((self.size * 0.42).clamp(14.0, 26.0), 600.0))
                            .color(if self.disabled { c.text_disabled } else { c.text }),
                    ),
            );
        }
        // The transparent editor sits over the boxes and takes the pointer and keyboard.
        let overlay = el()
            .key(format!("{}-field", self.key))
            .w_full()
            .h(self.size)
            .child(boxes)
            .child(el().absolute(0.0, 0.0).w_full().h_full().child(field));
        let mut root = col().key(self.key.clone()).w_full().gap(0.0).child(overlay);
        if let Some(error) = self.error.as_ref().filter(|e| !e.is_empty()) {
            root = root.child(
                text(error.clone())
                    .key("error")
                    .font(t.typography.small)
                    .color(if self.disabled { c.text_disabled } else { c.danger.fg })
                    .wrap()
                    .w_full()
                    .pt(6.0)
                    .live_region(rune::LiveRegion::Assertive),
            );
        }
        if self.disabled {
            root = root.opacity(0.72);
        }
        root
    }
}

// ============================================================================================
// MonthPicker / YearPicker
// ============================================================================================
