
use super::*;

/// Multi-line text area bound to a [`TextEdit`]. Grows with its content up to `rows` / `max_rows`.
pub struct TextArea<'a> {
    pub(super) edit: &'a TextEdit,
    pub(super) label: Option<String>,
    pub(super) description: Option<String>,
    pub(super) error: Option<String>,
    pub(super) placeholder: String,
    pub(super) rows: usize,
    pub(super) max_rows: Option<usize>,
    pub(super) width: Option<f32>,
    pub(super) show_count: bool,
    pub(super) max_len: Option<usize>,
    pub(super) copyable: bool,
    pub(super) copy_label: Option<String>,
    pub(super) on_copy: Option<TxHandler>,
    pub(super) invalid: bool,
    pub(super) disabled: bool,
    pub(super) read_only: bool,
    pub(super) required: bool,
    pub(super) style: Option<TextStyle>,
    pub(super) key: Option<String>,
    pub(super) edits: EditActs,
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
        area = crate::style::hover_motion(area);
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
