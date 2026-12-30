//! Buttons, icon buttons and links.

use rune::{Color, El, Icon, Tx, el, row, text};
use rune_headless::{Acts, Button as HeadlessButton, format_shortcut};
use rune_tokens::{ControlSize, Theme};

use crate::style::{glyph, hover_motion, icon_gap, spinner};

/// Visual emphasis of a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    /// Solid accent fill for the primary action of a surface.
    #[default]
    Primary,
    /// Neutral raised fill with a border for secondary actions.
    Secondary,
    /// Tinted accent fill for medium-emphasis actions.
    Soft,
    /// Transparent with a border.
    Outline,
    /// Transparent until hovered; for toolbars and tertiary actions.
    Ghost,
    /// Solid danger fill for destructive actions.
    Danger,
    /// Text-only accent action shaped like a link.
    Link,
}

struct VariantColors {
    fill: Color,
    hover: Color,
    press: Color,
    text: Color,
    border: Option<Color>,
}

fn variant_colors(t: &Theme, variant: ButtonVariant) -> VariantColors {
    let c = &t.colors;
    let lift = if t.dark { Color::WHITE } else { Color::BLACK };
    match variant {
        ButtonVariant::Primary => VariantColors {
            fill: c.accent,
            hover: c.accent_hover,
            press: c.accent_active,
            text: c.text_on_accent,
            border: None,
        },
        ButtonVariant::Secondary => VariantColors {
            fill: c.surface_raised,
            hover: c.surface_hover,
            press: c.surface_active,
            text: c.text,
            border: Some(c.border),
        },
        ButtonVariant::Soft => VariantColors {
            fill: c.accent_soft,
            hover: c.accent_soft_hover,
            press: c.accent_soft_hover.mix(c.accent, 0.14),
            text: c.text_accent,
            border: None,
        },
        ButtonVariant::Outline => VariantColors {
            fill: Color::TRANSPARENT,
            hover: c.surface_hover,
            press: c.surface_active,
            text: c.text,
            border: Some(c.border),
        },
        ButtonVariant::Ghost => VariantColors {
            fill: Color::TRANSPARENT,
            hover: c.surface_hover,
            press: c.surface_active,
            text: c.text,
            border: None,
        },
        ButtonVariant::Danger => VariantColors {
            fill: c.danger.solid,
            hover: c.danger.solid.mix(lift, 0.12),
            press: c.danger.solid.mix(Color::BLACK, 0.14),
            text: c.danger.on_solid,
            border: None,
        },
        ButtonVariant::Link => VariantColors {
            fill: Color::TRANSPARENT,
            hover: c.accent_soft,
            press: c.accent_soft_hover,
            text: c.text_accent,
            border: None,
        },
    }
}

/// Push button with variants, five sizes, optional icons, loading state and shortcut hint.
///
/// ```ignore
/// Button::new("Save")
///     .variant(ButtonVariant::Primary)
///     .icon(&icons::CHECK)
///     .on_press(|s: &mut App| s.save())
///     .build(&theme)
/// ```
pub struct Button {
    label: String,
    variant: ButtonVariant,
    size: ControlSize,
    icon: Option<&'static Icon>,
    trailing_icon: Option<&'static Icon>,
    loading: bool,
    disabled: bool,
    full_width: bool,
    shortcut: Option<String>,
    key: Option<String>,
    acts: Acts,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Primary,
            size: ControlSize::Regular,
            icon: None,
            trailing_icon: None,
            loading: false,
            disabled: false,
            full_width: false,
            shortcut: None,
            key: None,
            acts: Acts::new(),
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Leading icon.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Trailing icon.
    pub fn trailing_icon(mut self, icon: &'static Icon) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Shows a spinner in place of the leading icon and suppresses presses.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Stretch to the parent's width.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Accelerator hint shown at the trailing edge, e.g. `"cmd+s"`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Root element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    /// Replaces the queued press handlers (used by composite components such as `Form`).
    pub(crate) fn with_acts(mut self, acts: Acts) -> Self {
        self.acts = acts;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let disabled = self.disabled || self.loading;
        let base = variant_colors(t, self.variant);
        let (fill, hover, press, text_color, border) = if self.disabled {
            let fill = match self.variant {
                ButtonVariant::Primary | ButtonVariant::Danger => c.surface_disabled,
                _ => base.fill,
            };
            (fill, fill, fill, c.text_disabled, base.border.map(|_| c.border_disabled))
        } else {
            (base.fill, base.hover, base.press, base.text, base.border)
        };

        let icon_sz = t.icon_size(self.size);
        let mut surface = row()
            .h(t.button_height(self.size))
            .px(t.button_padding_x(self.size))
            .gap(icon_gap(self.size))
            .items_center()
            .justify_center()
            .radius(t.control_radius(self.size))
            .fill(fill);
        if let Some(border) = border {
            surface = surface.border(1.0, border);
        }
        if !self.disabled && !self.loading {
            if hover != fill {
                surface = surface.hover_fill(hover);
            }
            if press != fill {
                surface = surface.press_fill(press);
            }
        }
        if self.loading {
            surface = surface.child(spinner(icon_sz, text_color));
        } else if let Some(icon) = self.icon {
            surface = surface.child(glyph(icon, icon_sz, text_color));
        }
        surface = surface.child(text(self.label.clone()).font(t.control_font(self.size)).color(text_color).truncate());
        if let Some(icon) = self.trailing_icon {
            surface = surface.child(glyph(icon, icon_sz, text_color));
        }
        if let Some(shortcut) = &self.shortcut {
            let hint = format_shortcut(shortcut);
            if !hint.is_empty() {
                surface = surface.child(
                    text(hint).font(t.typography.caption).color(text_color).opacity(if disabled { 0.6 } else { 0.78 }),
                );
            }
        }
        if self.full_width {
            surface = surface.w_full();
        }
        let surface = hover_motion(surface);

        let acts = if self.loading { Acts::new() } else { self.acts };
        let mut el = HeadlessButton::new(surface)
            .label(self.label.clone())
            .disabled(disabled)
            .with_acts(acts)
            .build();
        if self.loading {
            el = el.busy(true);
        }
        el = t.focus(el);
        if !disabled {
            el = el.press_scale(0.97);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// Visual emphasis of an [`IconButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconButtonVariant {
    /// Solid accent fill.
    #[default]
    Solid,
    /// Neutral raised fill with a border.
    Secondary,
    /// Tinted accent fill.
    Soft,
    /// Transparent until hovered.
    Ghost,
    /// Transparent, danger-coloured glyph on a danger tint when hovered.
    Danger,
}

/// Square icon-only button. An accessible name via [`IconButton::label`] is required.
pub struct IconButton {
    icon: &'static Icon,
    label: String,
    variant: IconButtonVariant,
    size: ControlSize,
    disabled: bool,
    loading: bool,
    selected: bool,
    help: Option<String>,
    key: Option<String>,
    acts: Acts,
}

impl IconButton {
    pub fn new(icon: &'static Icon) -> Self {
        Self {
            icon,
            label: String::new(),
            variant: IconButtonVariant::Ghost,
            size: ControlSize::Regular,
            disabled: false,
            loading: false,
            selected: false,
            help: None,
            key: None,
            acts: Acts::new(),
        }
    }

    /// Accessible name (required for screen readers).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn variant(mut self, variant: IconButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a spinner instead of the glyph and suppresses presses.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Toggle-button pressed state (e.g. a toolbar toggle).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Tooltip / help text (`El::help`).
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    /// Replaces the queued press handlers (used by composite components).
    pub(crate) fn with_acts(mut self, acts: Acts) -> Self {
        self.acts = acts;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let selected_fill = c.accent_soft;
        let (fill, hover, press, tint, border) = match self.variant {
            IconButtonVariant::Solid => (c.accent, c.accent_hover, c.accent_active, c.text_on_accent, None),
            IconButtonVariant::Secondary => (c.surface_raised, c.surface_hover, c.surface_active, c.text, Some(c.border)),
            IconButtonVariant::Soft => (
                c.accent_soft,
                c.accent_soft_hover,
                c.accent_soft_hover.mix(c.accent, 0.14),
                c.text_accent,
                None,
            ),
            IconButtonVariant::Ghost => {
                if self.selected {
                    (selected_fill, c.accent_soft_hover, c.accent_soft_hover, c.text_accent, None)
                } else {
                    (Color::TRANSPARENT, c.surface_hover, c.surface_active, c.text_muted, None)
                }
            }
            IconButtonVariant::Danger => {
                (Color::TRANSPARENT, c.danger.bg, c.danger.bg.mix(c.danger.solid, 0.12), c.danger.fg, None)
            }
        };
        let (fill, hover, press, tint, border) = if self.disabled {
            let fill = match self.variant {
                IconButtonVariant::Solid => c.surface_disabled,
                _ => Color::TRANSPARENT,
            };
            (fill, fill, fill, c.text_disabled, border.map(|_| c.border_disabled))
        } else {
            (fill, hover, press, tint, border)
        };

        let side = t.icon_button_size(self.size);
        let icon_sz = t.icon_size(self.size);
        let mut visual = el()
            .size(side, side)
            .center()
            .radius(t.control_radius(self.size))
            .fill(fill);
        if let Some(border) = border {
            visual = visual.border(1.0, border);
        }
        if !self.disabled && !self.loading {
            if hover != fill {
                visual = visual.hover_fill(hover);
            }
            if press != fill {
                visual = visual.press_fill(press);
            }
        }
        let mark = if self.loading { &rune_icons::LOADER } else { self.icon };
        let visual = hover_motion(visual.child(glyph(mark, icon_sz, tint)));

        let label = if self.label.trim().is_empty() { t.labels.button.clone() } else { self.label.clone() };
        let acts = if self.loading { Acts::new() } else { self.acts };
        let mut el = HeadlessButton::new(visual).label(label.clone()).disabled(self.disabled || self.loading);
        if let Some(help) = &self.help {
            el = el.description(help.clone());
        }
        if self.selected {
            el = el.pressed(true);
        }
        let mut el = el.with_acts(acts).build();
        if let Some(help) = self.help {
            el = el.help(help);
        }
        if self.loading {
            el = el.busy(true);
        }
        el = t.focus(el);
        if !self.disabled && !self.loading {
            el = el.press_scale(0.94);
        }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}

/// Inline text link with optional external-link marker.
pub struct Link {
    label: String,
    href: Option<String>,
    external: bool,
    icon: Option<&'static Icon>,
    size: ControlSize,
    disabled: bool,
    underline: bool,
    key: Option<String>,
    acts: Acts,
}

impl Link {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
            external: false,
            icon: None,
            size: ControlSize::Regular,
            disabled: false,
            underline: true,
            key: None,
            acts: Acts::new(),
        }
    }

    /// Destination URL. Exposed as help text; navigation is wired through [`Link::on_press`].
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Appends an external-link icon.
    pub fn external(mut self, external: bool) -> Self {
        self.external = external;
        self
    }

    /// Leading icon.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let color = if self.disabled { t.colors.text_disabled } else { t.colors.text_accent };
        let font = match self.size {
            ControlSize::Mini | ControlSize::Small => t.typography.small,
            ControlSize::Large | ControlSize::ExtraLarge => t.typography.body,
            ControlSize::Regular => t.typography.ui,
        };
        let icon_sz = t.icon_size(self.size);
        let mut label = el().child(text(self.label.clone()).font(font).color(color));
        if self.underline {
            label = label.border_sides([0.0, 0.0, 1.0, 0.0], color.alpha(if self.disabled { 0.4 } else { 0.5 })).pb(0.5);
        }
        let mut visual = row()
            .gap(4.0)
            .items_center()
            .radius(t.radius.xs)
            .px(2.0)
            .py(1.0)
            .child(label);
        if let Some(icon) = self.icon {
            visual = row().items_center().gap(4.0).child(glyph(icon, icon_sz, color)).child(visual);
        }
        if self.external {
            visual = row()
                .items_center()
                .gap(3.0)
                .child(visual)
                .child(glyph(&rune_icons::EXTERNAL_LINK, icon_sz, color));
        }
        let visual = hover_motion(visual);
        let mut el = visual.role("link").focusable(!self.disabled).press_on_return();
        if self.disabled {
            el = el.disabled(true);
        }
        el = self.acts.apply(el, !self.disabled);
        if let Some(href) = self.href {
            el = el.help(href);
        }
        el = t.focus(el);
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el
    }
}
