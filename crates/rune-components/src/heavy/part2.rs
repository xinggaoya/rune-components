
use super::*;

/// Toolbar commands of a [`RichTextEditor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RichTextAction {
    Bold,
    Italic,
    Underline,
    Code,
    Heading,
    Quote,
    BulletList,
    NumberedList,
    Table,
    Image,
    Embed,
}

impl RichTextAction {
    pub fn label(self) -> &'static str {
        match self {
            RichTextAction::Bold => "Bold",
            RichTextAction::Italic => "Italic",
            RichTextAction::Underline => "Underline",
            RichTextAction::Code => "Inline code",
            RichTextAction::Heading => "Heading",
            RichTextAction::Quote => "Quote",
            RichTextAction::BulletList => "Bulleted list",
            RichTextAction::NumberedList => "Numbered list",
            RichTextAction::Table => "Insert table",
            RichTextAction::Image => "Insert image",
            RichTextAction::Embed => "Insert embed",
        }
    }

    /// Localized toolbar label from `theme.labels`.
    pub fn label_for(self, t: &Theme) -> &str {
        match self {
            RichTextAction::Bold => &t.labels.action_bold,
            RichTextAction::Italic => &t.labels.action_italic,
            RichTextAction::Underline => &t.labels.action_underline,
            RichTextAction::Code => &t.labels.action_code,
            RichTextAction::Heading => &t.labels.action_heading,
            RichTextAction::Quote => &t.labels.action_quote,
            RichTextAction::BulletList => &t.labels.action_bullet_list,
            RichTextAction::NumberedList => &t.labels.action_numbered_list,
            RichTextAction::Table => &t.labels.action_table,
            RichTextAction::Image => &t.labels.action_image,
            RichTextAction::Embed => &t.labels.action_embed,
        }
    }

    pub(super) fn icon(self) -> &'static Icon {
        match self {
            RichTextAction::Bold => &rune_icons::BOLD,
            RichTextAction::Italic => &rune_icons::ITALIC,
            RichTextAction::Underline => &rune_icons::UNDERLINE,
            RichTextAction::Code => &rune_icons::CODE,
            RichTextAction::Heading => &rune_icons::FILE_TEXT,
            RichTextAction::Quote => &rune_icons::QUOTE,
            RichTextAction::BulletList => &rune_icons::LIST,
            RichTextAction::NumberedList => &rune_icons::SORT,
            RichTextAction::Table => &rune_icons::TABLE,
            RichTextAction::Image => &rune_icons::IMAGE,
            RichTextAction::Embed => &rune_icons::PAPERCLIP,
        }
    }

    pub(super) fn mark(self) -> Option<Mark> {
        match self {
            RichTextAction::Bold => Some(Mark::Bold),
            RichTextAction::Italic => Some(Mark::Italic),
            RichTextAction::Underline => Some(Mark::Underline),
            RichTextAction::Code => Some(Mark::Code),
            _ => None,
        }
    }

    pub(super) fn block(self) -> Option<Block> {
        match self {
            RichTextAction::Heading => Some(Block::Heading(2)),
            RichTextAction::Quote => Some(Block::Quote),
            RichTextAction::BulletList => Some(Block::Bullet(0)),
            RichTextAction::NumberedList => Some(Block::Numbered(0)),
            _ => None,
        }
    }

    /// Applies this command to the selection (an inline mark) or the current paragraph (a block).
    pub fn apply(self, edit: &mut TextEdit) {
        if let Some(mark) = self.mark() {
            edit.toggle_mark(mark);
        } else if let Some(block) = self.block() {
            edit.toggle_block(block);
        } else {
            match self {
                RichTextAction::Table => {
                    edit.insert_user("\n| Column 1 | Column 2 |\n| --- | --- |\n|  |  |\n");
                }
                RichTextAction::Image => edit.insert_pill("image", "Image"),
                RichTextAction::Embed => edit.insert_pill("embed", "Embed"),
                _ => {}
            }
        }
    }

    /// Whether the current selection or paragraph already carries this format.
    pub fn is_active(self, edit: &TextEdit) -> bool {
        if let Some(mark) = self.mark() {
            return edit.active_marks().iter().any(|m| m.same_kind(&mark));
        }
        let current = edit.current_block();
        match self {
            RichTextAction::Heading => current.heading_level().is_some(),
            RichTextAction::Quote => current == Block::Quote,
            RichTextAction::BulletList => matches!(current, Block::Bullet(_)),
            RichTextAction::NumberedList => matches!(current, Block::Numbered(_)),
            _ => false,
        }
    }
}

/// What-you-see-is-what-you-get rich text editor backed by Rune's rich [`TextEdit`] model: bold,
/// italic, underline and inline code are stored as marks and headings, quotes and lists as
/// paragraph blocks, and rendered inline (no markup characters in the text).
///
/// Initialize the bound edit as rich: `TextEdit::new(..).rich()` or `TextEdit::from_html(..)`.
/// The editor's `rich()` mode also handles `Cmd/Ctrl+B`, `I` and `U`, and pasting HTML keeps
/// formatting. Toolbar buttons highlight the format active at the caret.
///
/// ```ignore
/// RichTextEditor::new("notes", &s.notes)
///     .min_height(220.0)
///     .on_edit(|s: &mut App| &mut s.notes)
///     .on_change(|s: &mut App, _: &mut Tx| s.dirty = true)
///     .build(&theme)
/// ```
pub struct RichTextEditor<'a> {
    pub(super) key: String,
    pub(super) edit: &'a TextEdit,
    pub(super) label: Option<String>,
    pub(super) placeholder: Option<String>,
    pub(super) min_height: f32,
    pub(super) toolbar: bool,
    pub(super) read_only: bool,
    pub(super) edits: EditActs,
    pub(super) apply: Option<Rc<dyn Fn(RichTextAction) -> TxHandler>>,
}

impl<'a> RichTextEditor<'a> {
    pub fn new(key: impl Into<String>, edit: &'a TextEdit) -> Self {
        Self { key: key.into(), edit, label: None, placeholder: None, min_height: 200.0, toolbar: true, read_only: false, edits: EditActs::new(), apply: None }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height.max(96.0);
        self
    }

    pub fn toolbar(mut self, toolbar: bool) -> Self {
        self.toolbar = toolbar;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Binds the editor; toolbar commands mutate this `TextEdit` directly.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let lens: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens_edit = lens.clone();
        self.edits.edit(move |s: &mut S| lens_edit(s));
        self.apply = Some(Rc::new(move |action: RichTextAction| {
            let lens = lens.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                action.apply(lens(s));
                tx.instant();
            })
        }));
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
        let mut root = col()
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border)
            .clip_rounded(t.radius.lg)
            .focus_within_ring(1.0, -1.0, c.border_focus);
        if self.toolbar && !self.read_only {
            let actions = [
                RichTextAction::Bold,
                RichTextAction::Italic,
                RichTextAction::Underline,
                RichTextAction::Code,
                RichTextAction::Heading,
                RichTextAction::Quote,
                RichTextAction::BulletList,
                RichTextAction::NumberedList,
                RichTextAction::Table,
                RichTextAction::Image,
                RichTextAction::Embed,
            ];
            let mut bar = row()
                .key("toolbar")
                .w_full()
                .h(38.0)
                .px(6.0)
                .gap(2.0)
                .items_center()
                .fill(c.surface_sunken)
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border_subtle);
            for action in actions {
                let active = self.apply.is_some() && action.is_active(self.edit);
                let label = action.label_for(t);
                let button = row()
                    .key(format!("{}-{}", self.key, key_slug(action.label())))
                    .role("button")
                    .label(label.to_owned())
                    .size(28.0, 28.0)
                    .center()
                    .radius(t.radius.sm)
                    .fill(if active { c.accent_soft } else { Color::TRANSPARENT })
                    .hover_fill(if active { c.accent_soft_hover } else { c.surface_hover })
                    .press_fill(if active { c.accent_soft_hover } else { c.surface_active })
                    .child(glyph(action.icon(), 14.0, if active { c.text_accent } else { c.text_muted }))
                    .help(label.to_owned());
                // Toolbar buttons act on press without stealing focus from the editor.
                let mut button = button.key(format!("{}-{}", self.key, key_slug(action.label())));
                if let Some(apply) = &self.apply {
                    button = button.preserve_focus_on_press(true).focusable(true).press_on_return().chain_on_press(apply(action));
                    button = t.focus(button);
                } else {
                    button = button.disabled(true).opacity(0.45);
                }
                bar = bar.child(button);
            }
            root = root.child(bar);
        }
        let placeholder = self.placeholder.clone().unwrap_or_else(|| t.labels.write_something.clone());
        let rich_style = RichStyle {
            code_fg: Some(c.text_accent),
            code_bg: c.accent_soft,
            code_block_bg: c.surface_sunken,
            link: c.text_accent,
            quote_bar: c.border_strong,
            marker: Some(c.text_subtle),
        };
        let raw = text_input(self.edit, t.typography.body)
            .key("input")
            .color(c.text)
            .placeholder(placeholder.clone(), c.text_subtle)
            .caret(c.text, c.selection)
            .wrap()
            .rich_style(rich_style);
        let field = TextField::wrap(raw)
            .multiline(true)
            .label_opt(self.label.clone().or_else(|| Some(t.labels.rich_text_editor.clone())))
            .placeholder_text(placeholder)
            .read_only(self.read_only)
            .with_edits(self.edits)
            .build();
        root = root.child(col().key("body").w_full().min_h(self.min_height).padding(12.0).child(field));
        let _ = (TimeValue::new(0, 0), encode_qr(""), CalendarState::new(Date { year: 2026, month: 1, day: 1 }));
        root
    }
}

// ============================================================================================
// Kanban
// ============================================================================================
