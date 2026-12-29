
use super::*;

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
    pub(super) name: String,
    pub(super) icon: Option<&'static Icon>,
    pub(super) size: f32,
    pub(super) shape: AvatarShape,
    pub(super) color: Option<Color>,
    pub(super) muted: bool,
    pub(super) key: Option<String>,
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
            rune_tokens::readable_ink(base)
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

pub(super) fn initials_of(name: &str) -> String {
    let mut words = name.split_whitespace().filter(|w| !w.is_empty());
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.next_back().and_then(|w| w.chars().next());
    match (first, last) {
        (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".to_owned(),
    }
}

/// Overlapping row of avatars that collapses extra people into a `+N` bubble.
pub struct AvatarGroup {
    pub(super) avatars: Vec<Avatar>,
    pub(super) max: usize,
    pub(super) size: f32,
    pub(super) key: Option<String>,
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
                    .label(fill_template(&t.labels.more_count, &[("{n}", &(total - shown).to_string())]))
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
    pub(super) title: String,
    pub(super) value: String,
    pub(super) prefix: Option<String>,
    pub(super) suffix: Option<String>,
    pub(super) trend: Option<(Trend, String)>,
    pub(super) tone: Option<Tone>,
    pub(super) icon: Option<&'static Icon>,
    pub(super) key: Option<String>,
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
    pub(super) status: ResultStatus,
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) extra: Option<El>,
    pub(super) key: Option<String>,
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
