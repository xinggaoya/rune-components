//! Display helpers: avatars, statistics, results, descriptions, timelines, key caps, images and
//! virtualized lists.

use std::rc::Rc;

use rune::{Color, El, Icon, Pixels, ScrollSpec, SurfaceFit, col, el, row, text};
use rune_headless::Acts;
use rune_tokens::{Radius, Theme, Tone};

use crate::display::empty::Empty;
use crate::display::skeleton::Skeleton;
use crate::primitives::{ScrollAxis, with_scroll_bar};
use crate::style::{glyph, key_slug};

// ============================================================================================
// Avatar
// ============================================================================================

/// Shape of an [`Avatar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarShape {
    #[default]
    Circle,
    /// Rounded square.
    Rounded,
    /// Square corners.
    Square,
}

/// User or entity avatar: initials (or an icon) on a deterministic tinted disc.
///
/// ```ignore
/// Avatar::new("Maya Chen").size(36.0).build(&theme)
/// Avatar::new("Bot").icon(&icons::SPARKLES).build(&theme)
/// ```
pub struct Avatar {
    name: String,
    icon: Option<&'static Icon>,
    size: f32,
    shape: AvatarShape,
    color: Option<Color>,
    muted: bool,
    key: Option<String>,
}

impl Avatar {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), icon: None, size: 32.0, shape: AvatarShape::Circle, color: None, muted: false, key: None }
    }

    /// Draws an icon instead of initials.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Diameter in points (default 32).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(16.0, 128.0);
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    /// Explicit fill colour (default: derived from the name).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Neutral (muted) colouring for placeholders.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let tints = [t.colors.accent, t.colors.info.solid, t.colors.success.solid, t.colors.warning.solid, t.colors.danger.solid];
        let hash = self.name.chars().fold(0u32, |acc, ch| acc.wrapping_mul(31).wrapping_add(ch as u32));
        let base = self.color.unwrap_or_else(|| {
            if self.muted {
                t.colors.text_subtle
            } else {
                tints[hash as usize % tints.len()]
            }
        });
        let fill = if self.color.is_some() || self.muted { base } else { base.mix(t.colors.surface, if t.dark { 0.55 } else { 0.78 }) };
        let ink = if self.color.is_some() {
            if base.luminance() > 0.55 { Color::BLACK } else { Color::WHITE }
        } else if self.muted {
            t.colors.text_muted
        } else {
            base.mix(t.colors.text, if t.dark { 0.35 } else { 0.25 })
        };
        let radius = match self.shape {
            AvatarShape::Circle => Radius::FULL,
            AvatarShape::Rounded => t.radius.md,
            AvatarShape::Square => t.radius.xs,
        };
        let mut avatar = el()
            .key(self.key.clone().unwrap_or_else(|| format!("avatar-{}", key_slug(&self.name))))
            .size(self.size, self.size)
            .center()
            .radius(radius)
            .fill(fill)
            .shrink()
            .label(self.name.clone());
        if let Some(icon) = self.icon {
            avatar = avatar.child(glyph(icon, (self.size * 0.5).max(10.0), ink));
        } else {
            let initials = initials_of(&self.name);
            avatar = avatar.child(
                text(initials)
                    .font(rune::TextStyle::new((self.size * 0.4).clamp(9.0, 28.0), 600.0))
                    .color(ink),
            );
        }
        avatar
    }
}

fn initials_of(name: &str) -> String {
    let mut words = name.split_whitespace().filter(|w| !w.is_empty());
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.last().and_then(|w| w.chars().next());
    match (first, last) {
        (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".to_owned(),
    }
}

/// Overlapping row of avatars that collapses extra people into a `+N` bubble.
pub struct AvatarGroup {
    avatars: Vec<Avatar>,
    max: usize,
    size: f32,
    key: Option<String>,
}

impl AvatarGroup {
    pub fn new() -> Self {
        Self { avatars: Vec::new(), max: 4, size: 32.0, key: None }
    }

    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    pub fn names<I, S>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for name in names {
            self.avatars.push(Avatar::new(name));
        }
        self
    }

    /// Maximum avatars shown before the `+N` bubble (default 4).
    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let total = self.avatars.len();
        let shown = total.min(self.max);
        let mut group = row().key(self.key.unwrap_or_else(|| "avatar-group".to_owned())).items_center();
        for (index, mut avatar) in self.avatars.into_iter().enumerate().take(shown) {
            avatar = avatar.size(self.size);
            let avatar_el = avatar.build(t).border(2.0, t.colors.surface).radius(Radius::FULL);
            group = group.child(if index == 0 { avatar_el } else { avatar_el.ml(-self.size * 0.28) });
        }
        if total > shown {
            group = group.child(
                el()
                    .size(self.size, self.size)
                    .center()
                    .radius(Radius::FULL)
                    .fill(t.colors.surface_sunken)
                    .border(2.0, t.colors.surface)
                    .ml(-self.size * 0.28)
                    .label(format!("{} more", total - shown))
                    .child(text(format!("+{}", total - shown)).font(rune::TextStyle::new((self.size * 0.34).clamp(9.0, 14.0), 600.0)).color(t.colors.text_muted)),
            );
        }
        group
    }
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================================
// Statistic
// ============================================================================================

/// Direction of a statistic's trend indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Up,
    Down,
    Flat,
}

/// Headline number with title, prefix/suffix and an optional trend line.
///
/// ```ignore
/// Statistic::new("Revenue", "$48,290").prefix("$").trend(Trend::Up, "+12.4%").build(&theme)
/// ```
pub struct Statistic {
    title: String,
    value: String,
    prefix: Option<String>,
    suffix: Option<String>,
    trend: Option<(Trend, String)>,
    tone: Option<Tone>,
    icon: Option<&'static Icon>,
    key: Option<String>,
}

impl Statistic {
    pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
        Self { title: title.into(), value: value.into(), prefix: None, suffix: None, trend: None, tone: None, icon: None, key: None }
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Delta line under the value: arrow by direction, text and implied tone (success up, danger down).
    pub fn trend(mut self, direction: Trend, text: impl Into<String>) -> Self {
        self.trend = Some((direction, text.into()));
        self
    }

    /// Tones the value and icon.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let tone = self.tone.map(|tone| t.tone(tone));
        let value_ink = tone.map(|tc| tc.fg).unwrap_or(c.text);
        let mut head = row().items_center().gap(6.0);
        if let Some(icon) = self.icon {
            let tile = tone.map(|tc| tc.bg).unwrap_or(c.surface_sunken);
            head = head.child(
                el()
                    .size(26.0, 26.0)
                    .center()
                    .radius(t.radius.sm)
                    .fill(tile)
                    .a11y_hidden()
                    .child(glyph(icon, 14.0, tone.map(|tc| tc.fg).unwrap_or(c.text_muted))),
            );
        }
        head = head.child(text(self.title.clone()).font(t.typography.small).color(c.text_muted));
        let mut value_row = row().key("value").items_baseline().gap(2.0);
        if let Some(prefix) = &self.prefix {
            value_row = value_row.child(text(prefix.clone()).font(t.typography.heading).color(c.text_muted));
        }
        value_row = value_row.child(text(self.value.clone()).font(t.typography.display).color(value_ink));
        if let Some(suffix) = &self.suffix {
            value_row = value_row.child(text(suffix.clone()).font(t.typography.small).color(c.text_muted));
        }
        let mut root = col().key(self.key.unwrap_or_else(|| format!("statistic-{}", key_slug(&self.title)))).gap(4.0).items_start();
        root = root.child(head).child(value_row);
        if let Some((direction, label)) = &self.trend {
            let (icon_static, color) = match direction {
                Trend::Up => (&rune_icons::ARROW_UP, c.success.fg),
                Trend::Down => (&rune_icons::ARROW_DOWN, c.danger.fg),
                Trend::Flat => (&rune_icons::MINUS, c.text_muted),
            };
            root = root.child(
                row()
                    .key("trend")
                    .items_center()
                    .gap(4.0)
                    .child(glyph(icon_static, 12.0, color))
                    .child(text(label.clone()).font(t.typography.small_strong).color(color)),
            );
        }
        root
    }
}

// ============================================================================================
// Result
// ============================================================================================

/// Outcome kind of a [`Result`] page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResultStatus {
    #[default]
    Info,
    Success,
    Warning,
    Error,
    /// "Not found" (404) style outcome.
    NotFound,
    /// "Forbidden" (403) style outcome.
    Forbidden,
}

/// Result page: status icon, title, description and optional actions.
pub struct Result {
    status: ResultStatus,
    title: String,
    description: Option<String>,
    extra: Option<El>,
    key: Option<String>,
}

impl Result {
    pub fn new(status: ResultStatus, title: impl Into<String>) -> Self {
        Self { status, title: title.into(), description: None, extra: None, key: None }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Actions row shown under the description.
    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let (icon_static, tone) = match self.status {
            ResultStatus::Info => (&rune_icons::INFO, t.colors.info),
            ResultStatus::Success => (&rune_icons::CHECK_CIRCLE, t.colors.success),
            ResultStatus::Warning => (&rune_icons::ALERT_TRIANGLE, t.colors.warning),
            ResultStatus::Error => (&rune_icons::X_CIRCLE, t.colors.danger),
            ResultStatus::NotFound => (&rune_icons::INBOX, t.colors.info),
            ResultStatus::Forbidden => (&rune_icons::LOCK, t.colors.warning),
        };
        let mut root = col()
            .key(self.key.unwrap_or_else(|| "result".to_owned()))
            .items_center()
            .gap(10.0)
            .py(28.0)
            .px(16.0)
            .child(
                el()
                    .size(56.0, 56.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(tone.bg)
                    .a11y_hidden()
                    .child(glyph(icon_static, 28.0, tone.fg)),
            )
            .child(text(self.title.clone()).font(t.typography.title).color(c.text).align(rune::Align::Center));
        if let Some(description) = &self.description {
            root = root.child(
                text(description.clone())
                    .font(t.typography.body)
                    .color(c.text_muted)
                    .align(rune::Align::Center)
                    .max_w(420.0)
                    .wrap(),
            );
        }
        if let Some(extra) = self.extra {
            root = root.child(row().key("extra").gap(8.0).items_center().pt(8.0).child(extra));
        }
        root
    }
}

// ============================================================================================
// Descriptions
// ============================================================================================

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
    key: String,
    items: Vec<(String, El)>,
    columns: usize,
    bordered: bool,
    label_width: f32,
    min_cell: f32,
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
    title: String,
    description: Option<String>,
    time: Option<String>,
    tone: Tone,
    icon: Option<&'static Icon>,
    active: bool,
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
    key: String,
    items: Vec<TimelineItem>,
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
                    .color(if item.active { c.text } else { c.text }),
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

/// Keyboard key cap, or a chord such as `"cmd+shift+p"` drawn as separate caps.
///
/// ```ignore
/// Kbd::new("cmd+k").build(&theme)
/// Kbd::new("esc").size(ControlSize::Small).build(&theme)
/// ```
pub struct Kbd {
    keys: Vec<String>,
    size: f32,
    tone: Option<Tone>,
}

impl Kbd {
    /// Accepts `"cmd+k"`-style chords or a single key name.
    pub fn new(keys: impl Into<String>) -> Self {
        Self { keys: split_chord(&keys.into()), size: 12.0, tone: None }
    }

    pub fn keys<I, S>(keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self { keys: keys.into_iter().map(|k| k.into()).collect(), size: 12.0, tone: None }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(9.0);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let (fill, border, ink) = match self.tone {
            Some(Tone::Accent) => (c.accent_soft, c.accent_soft_hover, c.text_accent),
            Some(tone) => {
                let tc = t.tone(tone);
                (tc.bg, tc.border, tc.fg)
            }
            None => (c.surface, c.border, c.text_muted),
        };
        let mut row = row().key("kbd").items_center().gap(3.0).a11y_hidden();
        for (index, key) in self.keys.iter().enumerate() {
            if index > 0 {
                row = row.child(text("+").font(t.typography.caption).color(c.text_subtle));
            }
            let label = key_label(key);
            row = row.child(
                el()
                    .h(self.size * 1.6)
                    .min_w(self.size * 1.6)
                    .px(self.size * 0.42)
                    .center()
                    .radius(t.radius.xs)
                    .fill(fill)
                    .border(1.0, border)
                    .border_sides([0.0, 0.0, 2.0, 0.0], border)
                    .child(text(label).font(t.typography.caption).color(ink)),
            );
        }
        row
    }
}

fn split_chord(chord: &str) -> Vec<String> {
    let mut keys: Vec<String> = chord
        .split('+')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(|k| k.to_ascii_lowercase())
        .collect();
    if keys.is_empty() {
        keys.push(chord.trim().to_owned());
    }
    keys
}

fn key_label(key: &str) -> String {
    match key.to_ascii_lowercase().as_str() {
        "cmd" | "command" | "meta" | "super" => if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" }.to_owned(),
        "ctrl" | "control" => if cfg!(target_os = "macos") { "⌃" } else { "Ctrl" }.to_owned(),
        "alt" | "option" => if cfg!(target_os = "macos") { "⌥" } else { "Alt" }.to_owned(),
        "shift" => if cfg!(target_os = "macos") { "⇧" } else { "Shift" }.to_owned(),
        "enter" | "return" => "↵".to_owned(),
        "esc" | "escape" => "Esc".to_owned(),
        "backspace" => "⌫".to_owned(),
        "delete" | "del" => "⌦".to_owned(),
        "tab" => "⇥".to_owned(),
        "space" => "Space".to_owned(),
        "up" => "↑".to_owned(),
        "down" => "↓".to_owned(),
        "left" => "←".to_owned(),
        "right" => "→".to_owned(),
        other if other.chars().count() == 1 => other.to_uppercase(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

// ============================================================================================
// Image
// ============================================================================================

/// Load state of an [`Image`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageState {
    #[default]
    Loading,
    Loaded,
    Error,
}

/// Image frame with loading skeleton, error fallback, aspect ratio and rounded clipping.
pub struct Image<'a> {
    pixels: Option<&'a Pixels>,
    state: ImageState,
    alt: String,
    width: Option<f32>,
    height: f32,
    fit: SurfaceFit,
    rounded: Option<f32>,
    on_retry: Option<Rc<dyn Fn(&mut Acts)>>,
    key: Option<String>,
}

impl<'a> Image<'a> {
    /// `alt` is the accessible description.
    pub fn new(alt: impl Into<String>) -> Self {
        Self {
            pixels: None,
            state: ImageState::Loading,
            alt: alt.into(),
            width: None,
            height: 180.0,
            fit: SurfaceFit::Fit,
            rounded: None,
            on_retry: None,
            key: None,
        }
    }

    /// Decoded pixels to show once [`ImageState::Loaded`].
    pub fn pixels(mut self, pixels: &'a Pixels) -> Self {
        self.pixels = Some(pixels);
        self
    }

    pub fn state(mut self, state: ImageState) -> Self {
        self.state = state;
        self
    }

    /// Keeps the pixels' own aspect ratio inside the frame.
    pub fn contain(mut self) -> Self {
        self.fit = SurfaceFit::Fit;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(16.0);
        self
    }

    /// Clips the image to rounded corners.
    pub fn rounded(mut self, radius: f32) -> Self {
        self.rounded = Some(radius);
        self
    }

    /// Called when the retry button in the error state is pressed.
    pub fn on_retry<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_retry = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut frame = el()
            .key(self.key.unwrap_or_else(|| "image".to_owned()))
            .h(self.height)
            .w_full()
            .center()
            .fill(c.surface_sunken)
            .border(1.0, c.border_subtle)
            .role("img")
            .label(self.alt.clone());
        if let Some(w) = self.width {
            frame = frame.w(w);
        }
        if let Some(radius) = self.rounded {
            frame = frame.radius(radius).clip_rounded(radius);
        }
        match self.state {
            ImageState::Loading => {
                frame = frame.child(el().absolute(0.0, 0.0).w_full().h_full().child(Skeleton::new().height(self.height).radius(0.0).build(t)));
            }
            ImageState::Error => {
                let action = self.on_retry.as_ref().map(|retry| {
                    let mut acts = rune_headless::Acts::new();
                    retry(&mut acts);
                    crate::button::Button::new(t.labels.retry.clone())
                        .variant(crate::button::ButtonVariant::Secondary)
                        .size(rune_tokens::ControlSize::Small)
                        .with_acts(acts)
                        .build(t)
                        .key("retry")
                });
                let mut body = Empty::new().compact(true).title("Image failed to load").description(self.alt.clone());
                if let Some(action) = action {
                    body = body.action(action);
                }
                frame = frame.child(body.build(t));
            }
            ImageState::Loaded => match self.pixels {
                Some(pixels) => frame = frame.child(el().absolute(0.0, 0.0).w_full().h_full().pixels_fit(pixels, self.fit)),
                None => frame = frame.child(glyph(&rune_icons::IMAGE, 22.0, c.text_subtle)),
            },
        }
        frame
    }
}

// ============================================================================================
// VirtualList / VirtualGrid
// ============================================================================================

/// Virtualized vertical list: builds and mounts only the rows in (and near) the viewport.
///
/// ```ignore
/// VirtualList::new("log", s.rows.len(), 28.0, |i| text(format!("row {i}")).into())
///     .height(320.0)
///     .build(&theme)
/// ```
pub struct VirtualList {
    key: String,
    count: usize,
    row_height: f32,
    overscan: Option<(f32, f32)>,
    keep_mounted_up_to: Option<usize>,
    build: Rc<dyn Fn(usize) -> El>,
}

impl VirtualList {
    /// `build` runs lazily for visible rows only and receives the row index.
    pub fn new(key: impl Into<String>, count: usize, row_height: f32, build: impl Fn(usize) -> El + 'static) -> Self {
        Self {
            key: key.into(),
            count,
            row_height: row_height.max(1.0),
            overscan: None,
            keep_mounted_up_to: None,
            build: Rc::new(build),
        }
    }

    /// Points of rows kept mounted beyond the viewport on each side.
    pub fn overscan(mut self, before: f32, after: f32) -> Self {
        self.overscan = Some((before.max(0.0), after.max(0.0)));
        self
    }

    /// Mounts every row when the count is at most `cap`.
    pub fn keep_mounted_up_to(mut self, cap: usize) -> Self {
        self.keep_mounted_up_to = Some(cap);
        self
    }

    /// Builds the scroll viewport. Inside a bounded parent, the viewport fills it with `.grow(1.0)`.
    pub fn build(self, t: &Theme) -> El {
        let key = self.key;
        let build = self.build;
        let key_clone = key.clone();
        let mut list = col()
            .key(format!("{key}-rows"))
            .w_full()
            .virtual_rows_erased(
                self.count,
                self.row_height,
                move |_, i| format!("{key_clone}-row-{i}").into(),
                move |_, i| build(i),
            );
        if let Some((before, after)) = self.overscan {
            list = list.virtual_overscan(before, after);
        }
        if let Some(cap) = self.keep_mounted_up_to {
            list = list.virtual_keep_mounted_up_to(cap);
        }
        let viewport = col().key(key.clone()).scroll(ScrollSpec { stick_bottom: false }).child(list);
        with_scroll_bar(viewport, &key, ScrollAxis::Vertical, t).w_full().grow(1.0).min_h(0.0)
    }
}

/// Virtualized uniform grid (windowed rows and columns).
pub struct VirtualGrid {
    key: String,
    count: usize,
    cell: (f32, f32),
    cols: Option<usize>,
    build: Rc<dyn Fn(usize) -> El>,
}

impl VirtualGrid {
    pub fn new(key: impl Into<String>, count: usize, cell_w: f32, cell_h: f32, build: impl Fn(usize) -> El + 'static) -> Self {
        Self { key: key.into(), count, cell: (cell_w.max(1.0), cell_h.max(1.0)), cols: None, build: Rc::new(build) }
    }

    /// Number of columns (defaults to as many as fit the viewport width).
    pub fn columns(mut self, cols: usize) -> Self {
        self.cols = Some(cols.max(1));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let key = self.key;
        let build = self.build;
        let key_clone = key.clone();
        let mut grid = col().key(format!("{key}-cells")).w_full().virtual_grid_erased(
            self.count,
            self.cell,
            move |_, i| format!("{key_clone}-cell-{i}").into(),
            move |_, i| build(i),
        );
        if let Some(cols) = self.cols {
            grid = grid.virtual_grid_cols(cols);
        }
        let viewport = col().key(key.clone()).scroll(ScrollSpec { stick_bottom: false }).child(grid);
        with_scroll_bar(viewport, &key, ScrollAxis::Vertical, t).w_full().h(320.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        col().key("root").w_full().h_full().child(
            el().key("host").h(220.0).w_full().child(
                VirtualList::new("rows", 50, 30.0, |i| el().key(format!("row-{i}")).w_full().h(30.0)).build(&t),
            ),
        )
    }

    #[test]
    fn virtual_list_stacks_rows_vertically_and_scrolls() {
        let mut rt = Runtime::new((), view, (400.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let r0 = rt.presented("rows-row-0").expect("first row").0;
        let r1 = rt.presented("rows-row-1").expect("second row").0;
        assert!((r0[0] - r1[0]).abs() < 0.5, "rows share the same left edge: {r0:?} vs {r1:?}");
        assert!((r1[1] - (r0[1] + 30.0)).abs() < 0.5, "rows stack vertically: {r0:?} vs {r1:?}");
        let (_, bar) = rt.presented("rows-scrollbar").expect("bar track");
        assert!(bar > 0.99, "bar shows while the list overflows: {bar}");
        rt.wheel(200.0, 100.0, -120.0);
        for i in 1..=40 {
            rt.frame(i as f64 / 60.0);
        }
        let moved = rt.presented("rows-row-0").map(|v| v.0).unwrap_or([0.0; 4]);
        assert!(moved[1] < r0[1] - 40.0, "wheel scrolls the virtual list: {r0:?} -> {moved:?}");
    }
}
