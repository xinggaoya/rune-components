
use super::*;

/// Keyboard key cap, or a chord such as `"cmd+shift+p"` drawn as separate caps.
///
/// ```ignore
/// Kbd::new("cmd+k").build(&theme)
/// Kbd::new("esc").size(ControlSize::Small).build(&theme)
/// ```
pub struct Kbd {
    pub(super) keys: Vec<String>,
    pub(super) size: f32,
    pub(super) tone: Option<Tone>,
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
        let mut row = row().items_center().gap(3.0);
        for (index, key) in self.keys.iter().enumerate() {
            if index > 0 {
                row = row.child(text("+").font(t.typography.caption).color(c.text_subtle));
            }
            let label = key_label(t, key);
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

/// Alias of [`Kbd`], matching the `Keybind` name used in the component catalog.
pub type Keybind = Kbd;

pub(super) fn split_chord(chord: &str) -> Vec<String> {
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

pub(super) fn key_label(t: &Theme, key: &str) -> String {
    let labels = &t.labels;
    match key.to_ascii_lowercase().as_str() {
        "cmd" | "command" | "meta" | "super" => if cfg!(target_os = "macos") { "⌘".to_owned() } else { labels.key_ctrl.clone() },
        "ctrl" | "control" => if cfg!(target_os = "macos") { labels.key_ctrl_symbol.clone() } else { labels.key_ctrl.clone() },
        "alt" | "option" => if cfg!(target_os = "macos") { labels.key_alt_symbol.clone() } else { labels.key_alt.clone() },
        "shift" => if cfg!(target_os = "macos") { labels.key_shift_symbol.clone() } else { labels.key_shift.clone() },
        "enter" | "return" => "↵".to_owned(),
        "esc" | "escape" => labels.key_escape.clone(),
        "backspace" => "⌫".to_owned(),
        "delete" | "del" => "⌦".to_owned(),
        "tab" => "⇥".to_owned(),
        "space" => labels.key_space.clone(),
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
    pub(super) pixels: Option<&'a Pixels>,
    pub(super) state: ImageState,
    pub(super) alt: String,
    pub(super) width: Option<f32>,
    pub(super) height: f32,
    pub(super) fit: SurfaceFit,
    pub(super) rounded: Option<f32>,
    pub(super) aspect: Option<f32>,
    pub(super) caption: Option<String>,
    pub(super) on_retry: Option<Rc<dyn Fn(&mut Acts)>>,
    pub(super) key: Option<String>,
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
            aspect: None,
            caption: None,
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

    /// Keeps the whole image visible inside the frame (letterboxed, default).
    pub fn contain(mut self) -> Self {
        self.fit = SurfaceFit::Fit;
        self
    }

    /// Scales uniformly so the frame is fully covered, cropping overflow (object-fit: cover).
    pub fn cover(mut self) -> Self {
        self.fit = SurfaceFit::Fill;
        self
    }

    /// Stretches the image to the frame's exact size without preserving aspect ratio.
    pub fn stretch(mut self) -> Self {
        self.fit = SurfaceFit::Stretch;
        self
    }

    /// Explicit fit mode ([`SurfaceFit::Fit`], [`SurfaceFit::Fill`], [`SurfaceFit::Stretch`]).
    pub fn fit(mut self, fit: SurfaceFit) -> Self {
        self.fit = fit;
        self
    }

    /// Fixes the frame's width-over-height ratio (e.g. `16.0 / 9.0`); the height follows the
    /// available width instead of using [`Image::height`].
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() && ratio > 0.0 {
            self.aspect = Some(ratio);
        }
        self
    }

    /// Optional caption rendered under the frame inside the same root key.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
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
        let root_key = self.key.unwrap_or_else(|| "image".to_owned());
        let frame_key = if self.caption.is_some() { format!("{root_key}-frame") } else { root_key.clone() };
        let mut frame = el()
            .key(frame_key)
            .w_full()
            .center()
            .fill(c.surface_sunken)
            .border(1.0, c.border_subtle);
        if let Some(ratio) = self.aspect {
            frame = frame.aspect_ratio(ratio);
        } else {
            frame = frame.h(self.height);
        }
        if let Some(w) = self.width {
            frame = frame.w(w);
        }
        if let Some(radius) = self.rounded {
            frame = frame.radius(radius).clip_rounded(radius);
        }
        match self.state {
            ImageState::Loading => {
                let skeleton = Skeleton::new().height(self.height).radius(0.0).build(t);
                frame = frame
                    .role("img")
                    .label(self.alt.clone())
                    .busy(true)
                    .child(el().absolute(0.0, 0.0).w_full().h_full().child(skeleton));
            }
            ImageState::Error => {
                frame = frame.role("group").label(self.alt.clone());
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
                let mut body = Empty::new().compact(true).title(t.labels.image_load_failed.clone()).description(self.alt.clone());
                if let Some(action) = action {
                    body = body.action(action);
                }
                frame = frame.child(body.build(t));
            }
            ImageState::Loaded => {
                frame = frame.role("img").label(self.alt.clone());
                match self.pixels {
                    Some(pixels) => frame = frame.child(el().absolute(0.0, 0.0).w_full().h_full().pixels_fit(pixels, self.fit)),
                    None => frame = frame.child(glyph(&rune_icons::IMAGE, 22.0, c.text_subtle)),
                }
            }
        }
        match self.caption {
            Some(caption) => col()
                .key(root_key)
                .w_full()
                .gap(4.0)
                .child(frame)
                .child(text(caption).font(t.typography.caption).color(c.text_muted).truncate()),
            None => frame,
        }
    }
}

// ============================================================================================
// VirtualList / VirtualGrid
// ============================================================================================
