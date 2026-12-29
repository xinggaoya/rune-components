
use super::*;

/// One card of a [`Kanban`] column.
#[derive(Clone, Debug)]
pub struct KanbanCard {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) tags: Vec<String>,
    pub(super) tone: Tone,
}

impl KanbanCard {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), description: None, tags: Vec::new(), tone: Tone::Neutral }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Accent colour of the card's leading strip.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// One column (lane) of a [`Kanban`] board.
#[derive(Clone, Debug)]
pub struct KanbanColumn {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) cards: Vec<KanbanCard>,
    pub(super) limit: Option<usize>,
}

impl KanbanColumn {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), cards: Vec::new(), limit: None }
    }

    pub fn card(mut self, card: KanbanCard) -> Self {
        self.cards.push(card);
        self
    }

    pub fn cards(mut self, cards: impl IntoIterator<Item = KanbanCard>) -> Self {
        self.cards.extend(cards);
        self
    }

    /// Work-in-progress limit; the column header shows `n / limit`.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn card_count(&self) -> usize {
        self.cards.len()
    }

    /// Position of the card with `card_id`, if present.
    pub fn cards_pos(&self, card_id: &str) -> Option<usize> {
        self.cards.iter().position(|card| card.id == card_id)
    }

    /// Removes and returns the card at `index`.
    pub fn cards_remove(&mut self, index: usize) -> KanbanCard {
        self.cards.remove(index)
    }

    /// Inserts a card at `index` (clamped to the end).
    pub fn cards_insert(&mut self, index: usize, card: KanbanCard) {
        self.cards.insert(index.min(self.cards.len()), card);
    }

    /// Appends a card at the end of the column.
    pub fn cards_push(&mut self, card: KanbanCard) {
        self.cards.push(card);
    }
}

pub(super) type MoveFn = Rc<dyn Fn(&str, &str, Option<usize>) -> TxHandler>;

/// Kanban board: drag cards vertically to reorder within a column, or use the arrow buttons to
/// move a card to the previous/next column.
///
/// ```ignore
/// Kanban::new("board", &s.kanban_columns)
///     .on_move(|s: &mut App, card, to_column, to_index, _: &mut Tx| s.move_card(card, to_column, to_index))
///     .build(&theme)
/// ```
pub struct Kanban<'a> {
    pub(super) key: String,
    pub(super) columns: &'a [KanbanColumn],
    pub(super) on_move: Option<MoveFn>,
}

impl<'a> Kanban<'a> {
    pub fn new(key: impl Into<String>, columns: &'a [KanbanColumn]) -> Self {
        Self { key: key.into(), columns, on_move: None }
    }

    /// Called with `(card_id, to_column_id, to_index)` when a card is dropped in a new slot or
    /// moved with the column arrows (`to_index = None` moves it to the end of the target column).
    pub fn on_move<S: 'static>(mut self, f: impl Fn(&mut S, &str, &str, Option<usize>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_move = Some(Rc::new(move |card: &str, column: &str, index: Option<usize>| {
            let f = f.clone();
            let card = card.to_owned();
            let column = column.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &card, &column, index, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let count = self.columns.len();
        let mut board = row().key(self.key.clone()).w_full().gap(12.0).items_start();
        for (col_index, column) in self.columns.iter().enumerate() {
            let over_limit = column.limit.is_some_and(|limit| column.cards.len() > limit);
            let mut lane = col()
                .key(format!("{}-col-{}", self.key, key_slug(&column.id)))
                .grow(1.0)
                .min_w(180.0)
                .gap(8.0)
                .padding(8.0)
                .radius(t.radius.lg)
                .fill(c.surface_sunken);
            let mut head = row().key("head").w_full().items_center().gap(6.0).px(4.0).child(
                text(column.title.clone()).font(t.typography.small_strong).color(c.text).grow(1.0),
            );
            let counter = match column.limit {
                Some(limit) => format!("{} / {limit}", column.cards.len()),
                None => column.cards.len().to_string(),
            };
            head = head.child(
                text(counter)
                    .font(t.typography.caption)
                    .color(if over_limit { c.danger.fg } else { c.text_subtle }),
            );
            lane = lane.child(head);
            let card_count = column.cards.len();
            for (card_index, card) in column.cards.iter().enumerate() {
                let strip = tone_color(t, card.tone);
                let mut card_el = col()
                    .key(format!("{}-card-{}", self.key, key_slug(&card.id)))
                    .w_full()
                    .gap(4.0)
                    .padding(10.0)
                    .radius(t.radius.md)
                    .fill(c.surface)
                    .border(1.0, c.border_subtle)
                    .hover_border(c.border_strong)
                    .child(
                        row()
                            .items_center()
                            .gap(6.0)
                            .child(el().size(6.0, 14.0).radius(Radius::FULL).fill(strip).a11y_hidden())
                            .child(text(card.title.clone()).font(t.typography.ui_strong).color(c.text).grow(1.0).wrap()),
                    );
                if let Some(description) = &card.description {
                    card_el = card_el.child(text(description.clone()).font(t.typography.small).color(c.text_muted).wrap());
                }
                if !card.tags.is_empty() {
                    let mut tags = row().key("tags").gap(4.0).flex_wrap();
                    for tag in &card.tags {
                        tags = tags.child(
                            el()
                                .h(18.0)
                                .px(6.0)
                                .center()
                                .radius(Radius::FULL)
                                .fill(c.accent_soft)
                                .child(text(tag.clone()).font(t.typography.caption).color(c.text_accent)),
                        );
                    }
                    card_el = card_el.child(tags);
                }
                if self.on_move.is_some() {
                    // Move buttons to the previous / next column + drag to reorder within the lane.
                    let mut controls = row().key("controls").gap(4.0).items_center().justify_end();
                    if col_index > 0 {
                        let prev_col = &self.columns[col_index - 1].id;
                        let mut acts = Acts::new();
                        if let Some(on_move) = &self.on_move {
                            acts.press_handler(on_move(&card.id, prev_col, None));
                        }
                        let button = row()
                            .key(format!("{}-{}-prev", self.key, key_slug(&card.id)))
                            .role("button")
                            .label(fill_template(&t.labels.move_item_left, &[("{title}", &card.title)]))
                            .size(22.0, 22.0)
                            .center()
                            .radius(t.radius.xs)
                            .hover_fill(c.surface_hover)
                            .press_fill(c.surface_active)
                            .press_scale(0.92)
                            .child(glyph(&rune_icons::ARROW_LEFT, 12.0, c.text_muted));
                        controls = controls.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
                    }
                    if col_index + 1 < count {
                        let next_col = &self.columns[col_index + 1].id;
                        let mut acts = Acts::new();
                        if let Some(on_move) = &self.on_move {
                            acts.press_handler(on_move(&card.id, next_col, None));
                        }
                        let button = row()
                            .key(format!("{}-{}-next", self.key, key_slug(&card.id)))
                            .role("button")
                            .label(fill_template(&t.labels.move_item_right, &[("{title}", &card.title)]))
                            .size(22.0, 22.0)
                            .center()
                            .radius(t.radius.xs)
                            .hover_fill(c.surface_hover)
                            .press_fill(c.surface_active)
                            .press_scale(0.92)
                            .child(glyph(&rune_icons::ARROW_RIGHT, 12.0, c.text_muted));
                        controls = controls.child(t.focus(acts.apply(button.focusable(true).press_on_return(), true)));
                    }
                    card_el = card_el.child(controls);

                    // Vertical drag: reorder within the column once released over another card slot.
                    let offset = rune::Live::<[f32; 2]>::new([0.0, 0.0]);
                    let live = offset.clone();
                    let factory = self.on_move.clone();
                    let card_id = card.id.clone();
                    let col_id = column.id.clone();
                    let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| match d.phase {
                        Phase::Down => {}
                        Phase::Move => {
                            if d.dy.abs() < 6.0 && d.dx.abs() < 6.0 {
                                return;
                            }
                            live.set([0.0, d.dy]);
                            tx.live_only();
                        }
                        Phase::Up => {
                            let moved = d.dy.abs() >= 6.0;
                            if !moved {
                                return;
                            }
                            live.snap([0.0, 0.0]);
                            let pitch = (d.h + 8.0).max(1.0);
                            let delta = (d.dy / pitch).round() as i32;
                            if delta != 0 {
                                let target = (card_index as i32 + delta).clamp(0, card_count.saturating_sub(1) as i32) as usize;
                                if target != card_index {
                                    if let Some(factory) = &factory {
                                        factory(&card_id, &col_id, Some(target)).call(state, tx);
                                    }
                                } else {
                                    tx.live_only();
                                }
                            } else {
                                tx.live_only();
                            }
                        }
                    });
                    card_el = card_el.live_offset(&offset).on_drag_handler(drag).claims_drag_axis(false).touch_drag_axis(false);
                }
                lane = lane.child(card_el);
            }
            if column.cards.is_empty() {
                lane = lane.child(
                    el()
                        .key(format!("{}-empty", key_slug(&column.id)))
                        .w_full()
                        .h(52.0)
                        .center()
                        .radius(t.radius.md)
                        .border(1.0, c.border_subtle)
                        .border_dash(5.0, 4.0)
                        .child(text(t.labels.no_data.clone()).font(t.typography.caption).color(c.text_subtle)),
                );
            }
            board = board.child(lane);
        }
        board
    }
}

// ============================================================================================
// EventCalendar
// ============================================================================================
