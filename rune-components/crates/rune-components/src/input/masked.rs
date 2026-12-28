//! Masked input: template-guided text entry for phone numbers, card numbers, dates and codes.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use rune::{El, TextEdit, TextStyle, Tx, col, el, row, text, text_input};
use rune_headless::{EditActs, TextField};
use rune_tokens::{ControlSize, Theme};

/// Formats `input` against `mask`.
///
/// Mask characters: `9` accepts a digit, `a` a letter, `A` a letter converted to upper case, `*`
/// any alphanumeric character; every other character is a literal inserted automatically. Input
/// characters that do not fit the current slot are skipped.
///
/// ```
/// use rune_components::apply_mask;
/// assert_eq!(apply_mask("(999) 999-9999", "5551234567"), "(555) 123-4567");
/// assert_eq!(apply_mask("aa-9999", "ab12"), "ab-12");
/// ```
pub fn apply_mask(mask: &str, input: &str) -> String {
    let accepts = |slot: char, c: char| match slot {
        '9' => c.is_ascii_digit(),
        'a' | 'A' => c.is_alphabetic(),
        '*' => c.is_alphanumeric(),
        _ => false,
    };
    let rest: Vec<char> = input.chars().filter(|c| !c.is_control()).collect();
    let mask: Vec<char> = mask.chars().collect();
    let mut out = String::new();
    let mut next = 0usize;
    for (i, &slot) in mask.iter().enumerate() {
        if matches!(slot, '9' | 'a' | 'A' | '*') {
            let mut filled = false;
            while next < rest.len() {
                let c = rest[next];
                next += 1;
                if accepts(slot, c) {
                    if slot == 'A' {
                        out.extend(c.to_uppercase());
                    } else {
                        out.push(c);
                    }
                    filled = true;
                    break;
                }
            }
            if !filled {
                break;
            }
        } else {
            // Only insert the literal when some remaining input can fill the next slot.
            let next_slot = mask[i + 1..].iter().copied().find(|s| matches!(s, '9' | 'a' | 'A' | '*'));
            let Some(next_slot) = next_slot else {
                // Trailing literal with no slot after it: emit only if input was complete up to here.
                if rest[next..].iter().any(|c| accepts(next_slot.unwrap_or('*'), *c)) {
                    out.push(slot);
                }
                continue;
            };
            if rest[next..].iter().any(|c| accepts(next_slot, *c)) {
                out.push(slot);
            } else {
                break;
            }
        }
    }
    out
}

type ChangeList<S> = Rc<RefCell<Vec<Rc<dyn Fn(&mut S, &str, &mut Tx)>>>>;

/// Template-masked text field (phone numbers, card numbers, dates).
///
/// ```ignore
/// MaskedInput::new(&s.phone)
///     .mask("(999) 999-9999")
///     .label("Phone")
///     .placeholder("(___) ___-____")
///     .on_edit(|s: &mut App| &mut s.phone)
///     .on_change(|s: &mut App, text, _: &mut Tx| s.phone_text = text.to_owned())
///     .build(&theme)
/// ```
pub struct MaskedInput<'a> {
    edit: &'a TextEdit,
    mask: String,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    placeholder: String,
    size: ControlSize,
    width: Option<f32>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    key: Option<String>,
    edits: EditActs,
    change_listeners: Option<Rc<dyn Any>>,
}

impl<'a> MaskedInput<'a> {
    pub fn new(edit: &'a TextEdit) -> Self {
        Self {
            edit,
            mask: String::new(),
            label: None,
            description: None,
            error: None,
            placeholder: String::new(),
            size: ControlSize::Regular,
            width: None,
            invalid: false,
            disabled: false,
            read_only: false,
            required: false,
            key: None,
            edits: EditActs::new(),
            change_listeners: None,
        }
    }

    /// Template string; see [`apply_mask`] for the slot characters.
    pub fn mask(mut self, mask: impl Into<String>) -> Self {
        self.mask = mask.into();
        self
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

    /// Binds the editor and rewrites its text through the mask after every edit.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let format: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = format.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        let mask = self.mask.clone();
        let listeners: ChangeList<S> = Rc::new(RefCell::new(Vec::new()));
        self.change_listeners = Some(listeners.clone());
        self.edits.change(move |s: &mut S, tx: &mut Tx| {
            if !mask.is_empty() {
                let raw = format(s).text.clone();
                let masked = apply_mask(&mask, &raw);
                if masked != raw {
                    format(s).replace_text(masked);
                    tx.instant();
                }
            }
            let text = format(s).text.clone();
            let current = listeners.borrow().clone();
            for listener in current {
                listener(s, &text, tx);
            }
        });
        self
    }

    /// Called after every edit with the masked text: `(state, text, tx)`. Call after
    /// [`MaskedInput::on_edit`].
    pub fn on_change<S: 'static>(self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        if let Some(slot) = &self.change_listeners {
            if let Some(list) = slot.downcast_ref::<ChangeList<S>>() {
                list.borrow_mut().push(Rc::new(f));
            }
        }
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
        let style: TextStyle = match self.size {
            ControlSize::Mini | ControlSize::Small => t.typography.small,
            _ => t.typography.ui,
        };
        let lit = self.invalid && !self.disabled;
        let ink = if self.disabled { c.text_disabled } else if lit { c.danger.fg } else { c.text };
        let hint = if lit { c.danger.fg } else { c.text_subtle };
        let raw = text_input(self.edit, style)
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(ink)
            .placeholder(self.placeholder.clone(), hint)
            .caret(ink, c.selection);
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
            .with_edits(self.edits)
            .build();
        let ring_color = if lit { c.danger.fg } else { c.border_focus };
        let mut box_el = TextField::textbox_container(row())
            .key("field")
            .h(height)
            .px(px)
            .gap(4.0)
            .items_center()
            .radius(t.control_radius(self.size))
            .fill(c.surface)
            .border(1.0, if lit { c.danger.solid } else if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(t.metrics.focus_ring_width, t.metrics.focus_ring_offset, ring_color);
        if !self.disabled && !lit {
            box_el = box_el.hover_border(c.border_strong);
        }
        box_el = box_el.child(el().grow(1.0).min_w(0.0).child(field));
        let mut root = col().key(self.key.clone().unwrap_or_else(|| "masked-input".to_owned())).w_full().gap(0.0);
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
        }
        if self.disabled {
            root = root.opacity(0.72);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::apply_mask;

    #[test]
    fn masks_phone_card_and_codes() {
        assert_eq!(apply_mask("(999) 999-9999", "5551234567"), "(555) 123-4567");
        assert_eq!(apply_mask("(999) 999-9999", "555123"), "(555) 123");
        assert_eq!(apply_mask("9999 9999 9999 9999", "4111-1111-1111-1111"), "4111 1111 1111 1111");
        assert_eq!(apply_mask("aa-9999", "ab12"), "ab-12");
        assert_eq!(apply_mask("AA-99", "ab12"), "AB-12");
        assert_eq!(apply_mask("**-**", "a1!b2"), "a1-b2");
        assert_eq!(apply_mask("999", "12a3"), "123");
    }
}
