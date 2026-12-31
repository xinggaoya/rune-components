//! Select, multi-select and combobox dropdowns.

mod combobox;
mod multi;
#[allow(clippy::module_inception)]
mod select;

pub use combobox::Combobox;
pub use multi::MultiSelect;
pub use select::Select;

use std::rc::Rc;

use rune::{AnyPressHandler, El, HasPopup, Icon, Key, KeyEvent, KeyHandler, StateAccess, TextEdit, TextStyle, Transition, Tx, TxHandler, col, el, row, text, text_input};
use rune_headless::{Acts, Button as HeadlessButton, Dismiss, EditActs, Placement, Popover as HeadlessPopover, TextField};
use rune_tokens::{ControlSize, ElevationLevel, Theme};

use crate::primitives::ScrollArea;
use crate::style::{fill_template, glyph, hover_motion, key_slug};

/// One option in a [`Select`], [`MultiSelect`] or [`Combobox`].
#[derive(Clone, Debug)]
pub struct SelectOption {
    value: String,
    label: String,
    description: Option<String>,
    disabled: bool,
    heading: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), description: None, disabled: false, heading: false }
    }

    /// Non-selectable group heading rendered above the options that follow it.
    pub fn group(label: impl Into<String>) -> Self {
        Self { value: String::new(), label: label.into(), description: None, disabled: true, heading: true }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether this entry is a group heading rather than a selectable option.
    pub fn is_heading(&self) -> bool {
        self.heading
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    /// Secondary description text, if any.
    pub fn desc(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

impl From<&str> for SelectOption {
    fn from(value: &str) -> Self {
        SelectOption::new(value, value)
    }
}

impl From<(&str, &str)> for SelectOption {
    fn from((value, label): (&str, &str)) -> Self {
        SelectOption::new(value, label)
    }
}

impl From<String> for SelectOption {
    fn from(value: String) -> Self {
        SelectOption::new(value.clone(), value)
    }
}

type SelectFn = Rc<dyn Fn(&str, &mut Acts)>;
type CloseFactory = Rc<dyn Fn() -> TxHandler>;

fn select_act<S: 'static>(f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> SelectFn {
    let f = Rc::new(f);
    Rc::new(move |value: &str, acts: &mut Acts| {
        let f = f.clone();
        let value = value.to_owned();
        acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &value, tx));
    })
}

fn toggle_act<S: 'static>(f: impl Fn(&mut S) + 'static) -> Rc<dyn Fn(&mut Acts)> {
    let f = Rc::new(f);
    Rc::new(move |acts: &mut Acts| {
        let f = f.clone();
        acts.press(move |s: &mut S| f(s));
    })
}

fn close_act<S: 'static>(f: impl Fn(&mut S) + 'static) -> CloseFactory {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, _: &mut Tx| f(s))
    })
}

fn close_tx_act<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> CloseFactory {
    let f = Rc::new(f);
    Rc::new(move || {
        let f = f.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx))
    })
}

fn matches(option: &SelectOption, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    option.label.to_lowercase().contains(&q)
        || option.value.to_lowercase().contains(&q)
        || option.description.as_deref().is_some_and(|d| d.to_lowercase().contains(&q))
}

fn chevron(t: &Theme, open: bool, disabled: bool, size: ControlSize) -> El {
    let icon_static: &'static Icon = if open { &rune_icons::CHEVRON_UP } else { &rune_icons::CHEVRON_DOWN };
    let side = t.icon_size(size).clamp(12.0, 16.0);
    glyph(icon_static, side, if disabled { t.colors.text_disabled } else { t.colors.text_subtle })
}

fn trigger_font(t: &Theme, size: ControlSize) -> TextStyle {
    match size {
        ControlSize::Mini | ControlSize::Small => t.typography.small,
        ControlSize::Regular => t.typography.ui,
        ControlSize::Large | ControlSize::ExtraLarge => t.typography.body,
    }
}

fn focus_box(t: &Theme, disabled: bool, size: ControlSize) -> El {
    hover_motion(
        row()
            .w_full()
            .h(t.field_height(size))
            .px(t.field_padding_x(size))
            .gap(8.0)
            .items_center()
            .radius(t.control_radius(size))
            .fill(t.colors.surface)
            .border(1.0, if disabled { t.colors.border_disabled } else { t.colors.border }),
    )
}

fn panel(t: &Theme, width: Option<f32>) -> El {
    let mut p = col().key("panel").padding(6.0).gap(6.0).fill(t.colors.overlay).border(1.0, t.colors.border).radius(t.radius.lg).clip_rounded(t.radius.lg);
    p = match width {
        Some(w) => p.w(w),
        None => p.min_w(220.0),
    };
    t.elevate(p, ElevationLevel::Floating)
}

const VIRTUAL_THRESHOLD: usize = 48;

/// Right padding that keeps option rows clear of the overlay scrollbar (8 pt track + 2 pt inset)
/// so the thumb never covers row highlights or the selected checkmark.
const LIST_SCROLL_GUTTER: f32 = 10.0;

/// Options matching `query`, keeping a group heading only when at least one option below it matches.
fn visible_options(options: &[SelectOption], query: &str) -> Vec<SelectOption> {
    if query.trim().is_empty() {
        return options.to_vec();
    }
    let mut out = Vec::new();
    let mut pending: Option<SelectOption> = None;
    for option in options {
        if option.heading {
            pending = Some(option.clone());
        } else if matches(option, query) {
            if let Some(heading) = pending.take() {
                out.push(heading);
            }
            out.push(option.clone());
        }
    }
    out
}

fn option_row(
    t: &Theme,
    option: &SelectOption,
    selected: bool,
    active: bool,
    mode: OptionKind,
    select: Option<&SelectFn>,
    close: Option<&TxHandler>,
) -> El {
    let c = &t.colors;
    if option.heading {
        return col()
            .key(format!("group-{}", key_slug(&option.label)))
            .w_full()
            .pt(8.0)
            .pb(2.0)
            .px(8.0)
            .role("presentation")
            .a11y_hidden()
            .child(
                text(option.label.clone())
                    .font(t.typography.caption.tracking(0.05))
                    .color(c.text_subtle),
            );
    }
    let mut visual = row()
        .key(format!("option-{}", key_slug(&option.value)))
        .w_full()
        .min_h(32.0)
        .px(8.0)
        .py(5.0)
        .gap(8.0)
        .items_center()
        .radius(t.radius.sm)
        .fill(if selected && mode == OptionKind::Single {
            c.accent_soft
        } else if active && !option.disabled {
            c.surface_hover
        } else {
            rune::Color::TRANSPARENT
        });
    if !option.disabled {
        visual = visual
            .hover_fill(if selected && mode == OptionKind::Single { c.accent_soft_hover } else { c.surface_hover })
            .press_fill(if selected && mode == OptionKind::Single { c.accent_soft } else { c.surface_active });
    }
    let ink = if option.disabled {
        c.text_disabled
    } else if selected && mode == OptionKind::Single {
        c.text_accent
    } else {
        c.text
    };
    if mode == OptionKind::Multiple {
        let box_fill = if selected { c.accent } else { c.surface };
        let box_border = if selected { c.accent } else if option.disabled { c.border_disabled } else { c.border_strong };
        let mut check = el().size(16.0, 16.0).center().radius(t.radius.xs).fill(box_fill).border(1.5, box_border).a11y_hidden();
        if selected {
            check = check.child(glyph(&rune_icons::CHECK, 11.0, c.text_on_accent));
        }
        visual = visual.child(check);
    }
    let mut copy = col().grow(1.0).min_w(0.0).gap(0.0);
    copy = copy.child(text(option.label.clone()).font(t.typography.ui).color(ink).truncate());
    if let Some(description) = &option.description {
        copy = copy.child(
            text(description.clone())
                .font(t.typography.caption)
                .color(if option.disabled { c.text_disabled } else { c.text_muted })
                .truncate(),
        );
    }
    visual = visual.child(copy);
    if mode == OptionKind::Single && selected {
        visual = visual.child(glyph(&rune_icons::CHECK, 14.0, if option.disabled { c.text_disabled } else { c.text_accent }));
    }
    let visual = hover_motion(visual);
    let mut acts = Acts::new();
    if let Some(select) = select {
        select(&option.value, &mut acts);
    }
    let mut item = HeadlessButton::new(visual)
        .label(option.label.clone())
        .disabled(option.disabled)
        .with_acts(acts)
        .build();
    if mode == OptionKind::Single
        && let Some(close) = close {
            // `El::on_press` replaces, so chain the popup's close handler after choosing.
            item = item.chain_on_press(close.clone());
        }
    let item = item.role("option").a11y_selected(selected).focus_selected(selected);
    t.focus(item)
}

#[allow(clippy::too_many_arguments)]
fn options_panel(
    t: &Theme,
    key: &str,
    options: &[SelectOption],
    query: &str,
    is_selected: Rc<dyn Fn(&str) -> bool>,
    mode: OptionKind,
    select: Option<&SelectFn>,
    close: Option<&TxHandler>,
    max_height: f32,
    active: Option<&str>,
    row_height: f32,
) -> El {
    let c = &t.colors;
    let visible = visible_options(options, query);
    if visible.is_empty() {
        let empty = text(t.labels.no_results.clone())
            .key("empty")
            .font(t.typography.small)
            .color(c.text_subtle)
            .padding(10.0);
        let list = col().key("options").role("listbox").w_full().padding(2.0).pr(LIST_SCROLL_GUTTER).child(empty);
        return ScrollArea::vertical().key(format!("{key}-list")).child(list).build(t).w_full().max_h(max_height);
    }
    let active_key = active.map(|value| format!("option-{}", key_slug(value)));
    let list = if visible.len() > VIRTUAL_THRESHOLD {
        let rows: Rc<Vec<SelectOption>> = Rc::new(visible);
        let theme = t.clone();
        let rows_key = rows.clone();
        let rows_build = rows.clone();
        let sel = is_selected.clone();
        let select = select.cloned();
        let close = close.cloned();
        let active = active_key.clone();
        let mut list = el()
            .key("options")
            .role("listbox")
            .w_full()
            .pr(LIST_SCROLL_GUTTER)
            .virtual_rows_erased(
                rows_build.len(),
                row_height,
                move |_, i| format!("option-{}", key_slug(&rows_key[i].value)).into(),
                move |_, i| {
                    let option = &rows_build[i];
                    let is_active = active.as_deref() == Some(format!("option-{}", key_slug(&option.value)).as_str());
                    option_row(&theme, option, !option.heading && sel(&option.value), is_active, mode, select.as_ref(), close.as_ref())
                },
            );
        if let Some(active_key) = &active_key {
            list = list.active_descendant(active_key.clone());
        }
        list
    } else {
        let mut list = col()
            .key("options")
            .role("listbox")
            .focus_group()
            .focus_group_wrap(true)
            .gap(2.0)
            .w_full()
            .padding(2.0)
            .pr(LIST_SCROLL_GUTTER);
        if let Some(active_key) = &active_key {
            list = list.active_descendant(active_key.clone());
        }
        for option in &visible {
            let selected = !option.heading && is_selected(&option.value);
            let is_active = active_key.as_deref() == Some(format!("option-{}", key_slug(&option.value)).as_str());
            list = list.child(option_row(t, option, selected, is_active, mode, select, close));
        }
        list
    };
    ScrollArea::vertical().key(format!("{key}-list")).child(list).build(t).w_full().max_h(max_height)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OptionKind {
    Single,
    Multiple,
}

fn search_field(t: &Theme, key: &str, edit: &TextEdit, edits: EditActs) -> El {
    let style: TextStyle = t.typography.ui;
    let raw = text_input(edit, style)
        .key("input")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .color(t.colors.text)
        .placeholder(t.labels.search_placeholder.clone(), t.colors.text_subtle)
        .caret(t.colors.text, t.colors.selection);
    let field = TextField::wrap(raw)
        .single_line()
        .label(t.labels.search.clone())
        .placeholder_text(t.labels.search_placeholder.clone())
        .with_edits(edits)
        .build();
    row()
        .key("search")
        .w_full()
        .h(t.field_height(ControlSize::Small))
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(t.radius.sm)
        .fill(t.colors.surface)
        .border(1.0, t.colors.border)
        .focus_within_ring(1.0, -1.0, t.colors.border_focus)
        .child(glyph(&rune_icons::SEARCH, 13.0, t.colors.text_subtle))
        .child(field)
        .key(format!("{key}-search"))
}

