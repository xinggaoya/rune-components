//! Accordion: vertically stacked expandable sections.

use std::rc::Rc;

use rune::{El, Icon, Tx, col, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton};
use rune_tokens::Theme;

use crate::primitives::Collapse;
use crate::style::{glyph, hover_motion};

/// One section of an [`Accordion`].
pub struct AccordionItem {
    id: String,
    title: String,
    description: Option<String>,
    icon: Option<&'static Icon>,
    content: Option<El>,
    disabled: bool,
}

impl AccordionItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), description: None, icon: None, content: None, disabled: false }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Body shown while the section is expanded.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Expandable section list. Controlled through the list of expanded item ids.
///
/// ```ignore
/// Accordion::new([
///     AccordionItem::new("shipping", "Shipping").content(shipping_copy),
///     AccordionItem::new("returns", "Returns").content(returns_copy),
/// ], &s.open_sections)
/// .multiple(true)
/// .on_toggle(|s: &mut App, id: &str, open: bool, _: &mut Tx| {
///     if open { s.open_sections.push(id.to_owned()); } else { s.open_sections.retain(|x| x != id); }
/// })
/// .build(&theme)
/// ```
pub struct Accordion {
    key: Option<String>,
    items: Vec<AccordionItem>,
    expanded: Vec<String>,
    on_toggle: Option<Rc<dyn Fn(&str, bool, &mut Acts)>>,
    separators: bool,
}

impl Accordion {
    /// `expanded` holds the ids of the currently open sections.
    pub fn new(items: impl IntoIterator<Item = AccordionItem>, expanded: &[String]) -> Self {
        Self {
            key: None,
            items: items.into_iter().collect(),
            expanded: expanded.to_vec(),
            on_toggle: None,
            separators: true,
        }
    }

    /// Called with the item id and its requested open state.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_toggle = Some(Rc::new(move |id: &str, open: bool, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, open, tx));
        }));
        self
    }

    /// Hairline separators between sections (default `true`).
    pub fn separators(mut self, separators: bool) -> Self {
        self.separators = separators;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let root_key = self.key.clone().unwrap_or_else(|| "accordion".to_owned());
        let mut container = col()
            .key(self.key.unwrap_or_else(|| "accordion".to_owned()))
            .w_full()
            .radius(t.radius.lg)
            .fill(c.surface)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg);
        let count = self.items.len();
        for (i, item) in self.items.into_iter().enumerate() {
            let open = self.expanded.iter().any(|id| id == &item.id);
            let slug = crate::style::key_slug(&item.id);
            let mut header_row = row().gap(10.0).items_center().grow(1.0);
            if let Some(icon) = item.icon {
                header_row = header_row.child(glyph(
                    icon,
                    16.0,
                    if item.disabled { c.text_disabled } else if open { c.text_accent } else { c.text_muted },
                ));
            }
            let mut copy = col().grow(1.0).min_w(0.0).gap(1.0);
            copy = copy.child(
                text(item.title.clone())
                    .font(t.typography.ui_strong)
                    .color(if item.disabled { c.text_disabled } else { c.text }),
            );
            if let Some(description) = &item.description {
                copy = copy.child(
                    text(description.clone())
                        .font(t.typography.small)
                        .color(if item.disabled { c.text_disabled } else { c.text_muted }),
                );
            }
            header_row = header_row.child(copy);
            let chevron_glyph = glyph(&rune_icons::CHEVRON_DOWN, 14.0, if item.disabled { c.text_disabled } else { c.text_muted });
            header_row = header_row.child(chevron_glyph.rotate(if open { std::f32::consts::PI } else { 0.0 }));

            let mut acts = Acts::new();
            if let Some(toggle) = &self.on_toggle {
                toggle(&item.id, !open, &mut acts);
            }
            let mut header_visual = row()
                .key(format!("{root_key}-header-{slug}"))
                .w_full()
                .padding(12.0)
                .radius(t.radius.md)
                .child(header_row);
            if !item.disabled {
                header_visual = header_visual.hover_fill(c.surface_hover).press_fill(c.surface_active);
            }
            let header_visual = hover_motion(header_visual);
            let header = HeadlessButton::new(header_visual)
                .label(item.title.clone())
                .disabled(item.disabled)
                .with_acts(acts)
                .build()
                .expanded(open);
            let header = t.focus(header);

            let content_key = format!("{slug}-content");
            let header = header.controls(format!("{root_key}-{content_key}"));

            let body = item.content.unwrap_or_else(el);
            let collapse = Collapse::new(open)
                .child(
                    el()
                        .key(format!("{root_key}-{content_key}"))
                        .w_full()
                        .px(12.0)
                        .pb(12.0)
                        .child(body),
                )
                .build(t);

            let mut section = col().key(format!("{root_key}-section-{slug}")).w_full().child(header).child(collapse);
            if item.disabled {
                section = section.opacity(0.6);
            }
            container = container.child(section);
            if self.separators && i + 1 < count {
                container = container.child(el().key(format!("{root_key}-sep-{i}")).w_full().h(1.0).fill(c.border_subtle));
            }
        }
        container
    }
}
