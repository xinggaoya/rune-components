
use super::*;

/// A node of a [`NodeGraph`] canvas (coordinates in canvas points).
#[derive(Clone, Debug)]
pub struct GraphNode {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) subtitle: Option<String>,
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) tone: Tone,
}

impl GraphNode {
    pub fn new(id: impl Into<String>, title: impl Into<String>, x: f32, y: f32) -> Self {
        Self { id: id.into(), title: title.into(), subtitle: None, x, y, tone: Tone::Neutral }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// A directed connection between two node ids.
#[derive(Clone, Debug)]
pub struct GraphEdge {
    pub(super) from: String,
    pub(super) to: String,
}

impl GraphEdge {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self { from: from.into(), to: to.into() }
    }
}

pub(super) type NodeSelectFn = Rc<dyn Fn(&str) -> TxHandler>;
pub(super) type NodeMoveFn = Rc<dyn Fn(&str, f32, f32) -> TxHandler>;

/// Node graph canvas: nodes are draggable cards connected by edges.
///
/// ```ignore
/// NodeGraph::new("flow", &s.nodes, &s.edges)
///     .selected(s.selected_node.as_deref())
///     .on_select(|s: &mut App, id, _: &mut Tx| s.selected_node = Some(id.to_owned()))
///     .on_move(|s: &mut App, id, x, y, _: &mut Tx| s.move_node(id, x, y))
///     .build(&theme)
/// ```
pub struct NodeGraph<'a> {
    pub(super) key: String,
    pub(super) nodes: &'a [GraphNode],
    pub(super) edges: &'a [GraphEdge],
    pub(super) selected: Option<String>,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) node_width: f32,
    pub(super) node_height: f32,
    pub(super) on_select: Option<NodeSelectFn>,
    pub(super) on_move: Option<NodeMoveFn>,
}

impl<'a> NodeGraph<'a> {
    pub fn new(key: impl Into<String>, nodes: &'a [GraphNode], edges: &'a [GraphEdge]) -> Self {
        Self {
            key: key.into(),
            nodes,
            edges,
            selected: None,
            width: 0.0,
            height: 320.0,
            node_width: 148.0,
            node_height: 56.0,
            on_select: None,
            on_move: None,
        }
    }

    pub fn selected(mut self, selected: Option<&str>) -> Self {
        self.selected = selected.map(str::to_owned);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_select = Some(Rc::new(move |id: &str| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, tx))
        }));
        self
    }

    pub fn on_move<S: 'static>(mut self, f: impl Fn(&mut S, &str, f32, f32, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_move = Some(Rc::new(move |id: &str, x: f32, y: f32| {
            let f = f.clone();
            let id = id.to_owned();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &id, x, y, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let node_w = self.node_width;
        let node_h = self.node_height;
        let edges: Vec<(String, String)> = self.edges.iter().map(|e| (e.from.clone(), e.to.clone())).collect();
        let layout: Vec<(String, f32, f32)> = self.nodes.iter().map(|n| (n.id.clone(), n.x, n.y)).collect();
        let line_color = c.border_strong;
        let selected_id = self.selected.clone();
        let canvas = el()
            .key(format!("{}-edges", self.key))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .shape_with(move |[w, h], _| {
                let mut shape = Shape::new();
                for (from_id, to_id) in &edges {
                    let from = layout.iter().find(|n| &n.0 == from_id);
                    let to = layout.iter().find(|n| &n.0 == to_id);
                    if let (Some(a), Some(b)) = (from, to) {
                        let (ax, ay) = (a.1, a.2);
                        let (bx, by) = (b.1, b.2);
                        let start = [ax + node_w, ay + node_h * 0.5];
                        let end = [bx, by + node_h * 0.5];
                        if bx + node_w < ax {
                            // Back edge: route below the nodes.
                            let mid_y = (ay.max(by) + node_h + 18.0).min(h - 6.0);
                            let pts = vec![
                                [ax + node_w * 0.5, ay + node_h],
                                [ax + node_w * 0.5, mid_y],
                                [bx + node_w * 0.5, mid_y],
                                [bx + node_w * 0.5, by + node_h],
                            ];
                            shape = shape.stroke(pts, 1.75, line_color);
                        } else {
                            let dx = ((end[0] - start[0]).abs() * 0.5).max(30.0);
                            let pts = vec![start, [start[0] + dx, start[1]], [end[0] - dx, end[1]], end];
                            shape = shape.stroke(pts, 1.75, line_color);
                        }
                    }
                }
                let _ = w;
                shape
            });

        let mut graph = el().key(format!("{}-graph", self.key)).w_full().h(self.height).child(canvas);
        for node in self.nodes {
            let selected = selected_id.as_deref() == Some(node.id.as_str());
            let strip = tone_color(t, node.tone);
            let mut card = col()
                .key(format!("{}-node-{}", self.key, key_slug(&node.id)))
                .absolute(node.x, node.y)
                .w(node_w)
                .min_h(node_h)
                .gap(2.0)
                .padding(8.0)
                .radius(t.radius.md)
                .fill(c.surface)
                .border(if selected { 2.0 } else { 1.0 }, if selected { c.accent } else { c.border })
                .hover_border(c.border_strong)
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(el().size(6.0, 12.0).radius(Radius::FULL).fill(strip).a11y_hidden())
                        .child(text(node.title.clone()).font(t.typography.ui_strong).color(c.text).grow(1.0).truncate()),
                );
            if let Some(subtitle) = &node.subtitle {
                card = card.child(text(subtitle.clone()).font(t.typography.caption).color(c.text_muted).truncate());
            }
            if let Some(on_select) = &self.on_select {
                card = card.preserve_focus_on_press(true).focusable(true).press_on_return().a11y_selected(selected);
                let button = card;
                card = t.focus(button.chain_on_press(on_select(&node.id)));
            }
            if let Some(on_move) = &self.on_move {
                let factory = on_move.clone();
                let id = node.id.clone();
                let base_x = node.x;
                let base_y = node.y;
                let offset = rune::Live::<[f32; 2]>::new([0.0, 0.0]);
                let live = offset.clone();
                let drag = DragHandler::from_erased(move |state: StateAccess<'_>, d: &mut rune::Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        d.data_rect[0] = base_x;
                        d.data_rect[1] = base_y;
                    }
                    Phase::Move => {
                        if d.dx.abs() < 4.0 && d.dy.abs() < 4.0 {
                            return;
                        }
                        live.set([d.dx, d.dy]);
                        tx.live_only();
                    }
                    Phase::Up => {
                        live.snap([0.0, 0.0]);
                        if d.dx.abs() >= 4.0 || d.dy.abs() >= 4.0 {
                            let nx = (base_x + d.dx).max(0.0);
                            let ny = (base_y + d.dy).max(0.0);
                            factory(&id, nx.round(), ny.round()).call(state, tx);
                        } else {
                            tx.live_only();
                        }
                    }
                });
                card = card.live_offset(&offset).on_drag_handler(drag).touch_drags_at_once();
            }
            graph = graph.child(card);
        }
        let scroll_key = format!("{}-scroll", self.key);
        let viewport = col()
            .key(&scroll_key)
            .scroll_xy()
            .child(el().w(if self.width > 0.0 { self.width } else { 640.0 }).h(self.height).child(graph));
        with_scroll_bar(viewport, &scroll_key, ScrollAxis::Both, t)
            .key(self.key.clone())
            .w_full()
            .radius(t.radius.lg)
            .fill(c.canvas)
            .border(1.0, c.border_subtle)
            .clip_rounded(t.radius.lg)
    }
}

// ============================================================================================
// TimelineEditor
// ============================================================================================
