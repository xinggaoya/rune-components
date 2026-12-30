
use super::*;

/// Formats a key event as a `"cmd+shift+p"`-style chord (modifiers first, then the key).
pub fn shortcut_from_event(ev: &KeyEvent) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let key_name = match &ev.key {
        Key::Text(t) => {
            let trimmed = t.trim();
            if trimmed.is_empty() {
                "space".to_owned()
            } else {
                trimmed.to_lowercase()
            }
        }
        Key::Enter => "enter".to_owned(),
        Key::Escape => "esc".to_owned(),
        Key::Tab => "tab".to_owned(),
        Key::Backspace => "backspace".to_owned(),
        Key::Delete => "delete".to_owned(),
        Key::Up => "up".to_owned(),
        Key::Down => "down".to_owned(),
        Key::Left => "left".to_owned(),
        Key::Right => "right".to_owned(),
        Key::Home => "home".to_owned(),
        Key::End => "end".to_owned(),
        Key::PageUp => "pageup".to_owned(),
        Key::PageDown => "pagedown".to_owned(),
        Key::Command(c) => {
            // Modifier-only presses arrive as command keys; treat letters as the chord key.
            if c.is_ascii_alphanumeric() {
                c.to_string()
            } else {
                return None;
            }
        }
        Key::Function(n) => format!("f{n}"),
        _ => return None,
    };
    // Ctrl on Windows/Linux and Cmd on macOS both map to "cmd" in stored shortcuts.
    let is_modifier_only = key_name.chars().all(|ch| ch.is_ascii_alphabetic());
    let _ = is_modifier_only;
    if ev.mods.cmd || ev.mods.ctrl {
        parts.push("cmd".to_owned());
    }
    if ev.mods.alt {
        parts.push("alt".to_owned());
    }
    if ev.mods.shift {
        parts.push("shift".to_owned());
    }
    if parts.is_empty() && matches!(ev.key, Key::Text(_)) {
        // Plain typed characters are not shortcuts.
        return None;
    }
    parts.push(key_name);
    Some(parts.join("+"))
}

pub(super) type CaptureFactory = Rc<dyn Fn(Option<String>) -> TxHandler>;
pub(super) type ConflictFactory = Rc<dyn Fn(String) -> TxHandler>;

/// Records a keyboard shortcut while focused.
///
/// ```ignore
/// ShortcutRecorder::new("toggle-theme", s.toggle_shortcut.as_deref())
///     .recording(s.recording)
///     .on_start(|s: &mut App| s.recording = true)
///     .on_change(|s: &mut App, shortcut, _: &mut Tx| { s.toggle_shortcut = shortcut; s.recording = false; })
///     .build(&theme)
/// ```
pub struct ShortcutRecorder {
    pub(super) key: String,
    pub(super) value: Option<String>,
    pub(super) recording: bool,
    pub(super) disabled: bool,
    pub(super) on_start: Option<Rc<dyn Fn(&mut Acts)>>,
    pub(super) on_clear: Option<Rc<dyn Fn(&mut Acts)>>,
    pub(super) on_capture: Option<CaptureFactory>,
    pub(super) reserved: Vec<String>,
    pub(super) validate: Option<Rc<dyn Fn(&str) -> bool>>,
    pub(super) on_conflict: Option<ConflictFactory>,
}

impl ShortcutRecorder {
    pub fn new(key: impl Into<String>, value: Option<&str>) -> Self {
        Self {
            key: key.into(),
            value: value.map(str::to_owned),
            recording: false,
            disabled: false,
            on_start: None,
            on_clear: None,
            on_capture: None,
            reserved: Vec::new(),
            validate: None,
            on_conflict: None,
        }
    }

    /// Whether the recorder is listening for the next chord.
    pub fn recording(mut self, recording: bool) -> Self {
        self.recording = recording;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called when the field is pressed to begin recording.
    pub fn on_start<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_start = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    /// Called with `None` when the clear button is pressed.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_clear = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    /// Called with the recorded chord (or `None` when recording was cancelled with Escape).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_capture = Some(Rc::new(move |value: Option<String>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, value.as_deref(), tx))
        }));
        self
    }

    /// Shortcuts that are already used elsewhere; capturing them is rejected.
    pub fn reserved(mut self, shortcuts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.reserved = shortcuts.into_iter().map(|s| s.into().to_lowercase()).collect();
        self
    }

    /// Custom conflict check: returns `true` when `chord` is unavailable.
    pub fn conflicts(mut self, f: impl Fn(&str) -> bool + 'static) -> Self {
        self.validate = Some(Rc::new(f));
        self
    }

    /// Called with the rejected chord when a capture conflicts with a reserved or validated shortcut.
    pub fn on_conflict<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_conflict = Some(Rc::new(move |chord: String| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &chord, tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let mut field = row()
            .key(self.key.clone())
            .w_full()
            .h(t.field_height(ControlSize::Regular))
            .px(t.field_padding_x(ControlSize::Regular))
            .gap(8.0)
            .items_center()
            .radius(t.control_radius(ControlSize::Regular))
            .fill(if self.recording { c.accent_soft } else { c.surface })
            .border(1.0, if self.recording { c.border_focus } else if self.disabled { c.border_disabled } else { c.border })
            .focus_within_ring(1.0, -1.0, c.border_focus)
            .role("button")
            .label(t.labels.record_shortcut.clone());
        if !self.disabled && !self.recording {
            field = field.hover_border(c.border_strong);
        }
        field = crate::style::hover_motion(field);
        field = match (&self.value, self.recording) {
            (_, true) => field.child(
                text(t.labels.press_keys.clone())
                    .grow(1.0)
                    .font(t.typography.ui)
                    .color(c.text_accent)
                    .live_region(rune::LiveRegion::Polite),
            ),
            (Some(value), false) => field.child(
                row().gap(4.0).items_center().grow(1.0).child(crate::display::Kbd::new(value.clone()).build(t)),
            ),
            (None, false) => field.child(
                text(t.labels.not_set.clone())
                    .grow(1.0)
                    .font(t.typography.ui)
                    .color(if self.disabled { c.text_disabled } else { c.text_subtle }),
            ),
        };
        let mut acts = Acts::new();
        if let Some(start) = &self.on_start
            && !self.disabled && !self.recording {
                start(&mut acts);
            }
        let mut el = if self.recording && self.on_capture.is_some() {
            // While recording, keys are captured on the root element (focused via Tx::focus).
            let factory = self.on_capture.clone().unwrap();
            let reserved = self.reserved.clone();
            let validate = self.validate.clone();
            let conflict = self.on_conflict.clone();
            let handler = KeyHandler::from_erased(move |state: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
                if ev.key == Key::Escape {
                    factory(None).call(state, tx);
                    return true;
                }
                if ev.key == Key::Tab {
                    return false;
                }
                match shortcut_from_event(ev) {
                    Some(chord) if chord.contains('+') => {
                        let taken = reserved.iter().any(|r| r == &chord) || validate.as_ref().is_some_and(|f| f(&chord));
                        if taken {
                            if let Some(on_conflict) = &conflict {
                                on_conflict(chord).call(state, tx);
                            }
                        } else {
                            factory(Some(chord)).call(state, tx);
                        }
                        true
                    }
                    Some(_) => true,
                    None => true,
                }
            });
            acts.apply(field.focusable(true).press_on_return(), true).on_key_handler(handler)
        } else {
            acts.apply(field.focusable(!self.disabled).press_on_return(), !self.disabled)
        };
        el = t.focus(el);
        if self.value.is_some() && !self.disabled {
            let mut clear_acts = Acts::new();
            if let Some(clear) = &self.on_clear {
                clear(&mut clear_acts);
            }
            let x = row()
                .key(format!("{}-clear", self.key))
                .role("button")
                .label(t.labels.clear.clone())
                .size(22.0, 22.0)
                .center()
                .radius(t.radius.sm)
                .hover_fill(c.surface_hover)
                .child(glyph(&rune_icons::X, 12.0, c.text_muted));
            el = el.child(clear_acts.apply(x.focusable(true).press_on_return(), true));
        }
        el
    }
}

// ============================================================================================
// FindBar
// ============================================================================================
