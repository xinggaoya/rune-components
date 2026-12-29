
use super::*;

/// Responsive key/value list (`<dl>`-style).
///
/// ```ignore
/// Descriptions::new("account")
///     .item("Plan", "Pro")
///     .item("Seats", "12")
///     .columns(3)
///     .build(&theme)
/// ```
pub struct Descriptions {
    pub(super) key: String,
    pub(super) items: Vec<(String, El)>,
    pub(super) columns: usize,
    pub(super) bordered: bool,
    pub(super) label_width: f32,
    pub(super) min_cell: f32,
}

impl Descriptions {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), items: Vec::new(), columns: 2, bordered: false, label_width: 96.0, min_cell: 160.0 }
    }

    /// Adds a text value (styled with the theme in [`Descriptions::build`]).
    pub fn item(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.items.push((label.into(), text(value.into())));
        self
    }

    /// Adds a custom value element.
    pub fn item_el(mut self, label: impl Into<String>, value: El) -> Self {
        self.items.push((label.into(), value));
        self
    }

    /// Preferred column count (default 2); narrower containers fall back to fewer columns.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Wraps each item in a bordered cell row.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut grid = el().key(self.key).w_full().gap(12.0).items_start();
        grid = grid.auto_fit_columns(self.min_cell);
        for (label, value) in self.items {
            let mut value = value.font(t.typography.ui).color(c.text);
            let mut cell = row().key(format!("desc-{}", key_slug(&label))).gap(8.0).items_start().w_full().py(2.0);
            cell = cell.child(
                text(label)
                    .font(t.typography.small)
                    .color(c.text_muted)
                    .min_w(self.label_width * 0.6)
                    .max_w(self.label_width),
            );
            if self.bordered {
                let mut boxed = col().w_full().px(10.0).py(6.0).radius(t.radius.md).fill(c.surface).border(1.0, c.border_subtle);
                value = value.grow(1.0);
                boxed = boxed.child(cell.child(el().grow(1.0).min_w(0.0).child(value)));
                grid = grid.child(boxed);
            } else {
                cell = cell.child(el().grow(1.0).min_w(0.0).child(value));
                grid = grid.child(cell);
            }
        }
        grid
    }
}

// ============================================================================================
// Timeline
// ============================================================================================

/// One event of a [`Timeline`].
pub struct TimelineItem {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) time: Option<String>,
    pub(super) tone: Tone,
    pub(super) icon: Option<&'static Icon>,
    pub(super) active: bool,
}

impl TimelineItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), description: None, time: None, tone: Tone::Neutral, icon: None, active: false }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Highlights the item as the current one.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

/// Vertical timeline of events.
pub struct Timeline {
    pub(super) key: String,
    pub(super) items: Vec<TimelineItem>,
}

impl Timeline {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), items: Vec::new() }
    }

    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TimelineItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let count = self.items.len();
        let key = self.key.clone();
        let mut root = col().key(key.clone()).w_full().gap(0.0);
        for (index, item) in self.items.into_iter().enumerate() {
            let tc = t.tone(item.tone);
            let (dot_fill, dot_ink) = match item.tone {
                Tone::Neutral => (if item.active { c.accent_soft } else { c.surface_sunken }, if item.active { c.text_accent } else { c.text_muted }),
                _ => (tc.bg, tc.fg),
            };
            let mut marker = col().key("marker").w(22.0).items_center();
            marker = marker
                .child(
                    el()
                        .size(22.0, 22.0)
                        .center()
                        .radius(Radius::FULL)
                        .fill(dot_fill)
                        .border(1.0, if item.active { c.accent } else { c.border })
                        .a11y_hidden()
                        .child(match item.icon {
                            Some(icon) => glyph(icon, 12.0, dot_ink),
                            None => glyph(&rune_icons::DOT, 10.0, dot_ink),
                        }),
                )
                .child(if index + 1 < count {
                    el().w(2.0).grow(1.0).min_h(18.0).fill(c.border_subtle).a11y_hidden()
                } else {
                    el().w(2.0).grow(1.0)
                });
            let mut body = col().key("body").grow(1.0).min_w(0.0).gap(2.0).pb(18.0);
            let mut head = row().items_center().gap(8.0);
            head = head.child(
                text(item.title.clone())
                    .font(t.typography.ui_strong)
                    .color(c.text),
            );
            if let Some(time) = &item.time {
                head = head.child(text(time.clone()).font(t.typography.caption).color(c.text_subtle));
            }
            body = body.child(head);
            if let Some(description) = &item.description {
                body = body.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
            }
            root = root.child(
                row()
                    .key(format!("{key}-item-{index}"))
                    .w_full()
                    .gap(10.0)
                    .items_start()
                    .child(marker)
                    .child(body),
            );
        }
        root
    }
}

// ============================================================================================
// Kbd
// ============================================================================================
