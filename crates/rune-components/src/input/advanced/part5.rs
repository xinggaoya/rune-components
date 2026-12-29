
use super::*;

/// Status of one uploaded file.
#[derive(Clone, Debug, PartialEq)]
pub enum UploadStatus {
    /// Waiting to start.
    Queued,
    /// Uploading with progress `0.0..=1.0`.
    Uploading(f32),
    /// Finished.
    Done,
    /// Failed with a message.
    Error(String),
}

/// One file row of an [`Upload`] list.
#[derive(Clone, Debug)]
pub struct UploadFile {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) size: Option<String>,
    pub(super) bytes: Option<u64>,
    pub(super) status: UploadStatus,
}

impl UploadFile {
    pub fn new(id: impl Into<String>, name: impl Into<String>, status: UploadStatus) -> Self {
        Self { id: id.into(), name: name.into(), size: None, bytes: None, status }
    }

    pub fn size(mut self, size: impl Into<String>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Exact file size used by [`Upload::max_file_size`] validation.
    pub fn bytes(mut self, bytes: u64) -> Self {
        self.bytes = Some(bytes);
        self
    }
}

pub(super) type FilesFn = Rc<dyn Fn(Vec<PathBuf>) -> TxHandler>;
pub(super) type IdFn = Rc<dyn Fn(&str, &mut Acts)>;
pub(super) type HoverFn = Rc<dyn Fn(bool) -> TxHandler>;

/// Drag-and-drop upload area with a file list, per-file progress and retry/remove actions.
///
/// ```ignore
/// Upload::new("attachments", &s.files)
///     .hint("PNG, PDF up to 10 MB")
///     .multiple(true)
///     .on_drop(|s: &mut App, paths, _: &mut Tx| s.enqueue(paths))
///     .on_remove(|s: &mut App, id, _: &mut Tx| s.remove_file(id))
///     .on_browse(|s: &mut App| s.pick_files())
///     .build(&theme)
/// ```
pub struct Upload<'a> {
    pub(super) key: String,
    pub(super) files: &'a [UploadFile],
    pub(super) title: Option<String>,
    pub(super) hint: Option<String>,
    pub(super) accept: Option<Vec<String>>,
    pub(super) multiple: bool,
    pub(super) disabled: bool,
    pub(super) dragging: bool,
    pub(super) pick: bool,
    pub(super) height: f32,
    pub(super) on_drop: Option<FilesFn>,
    pub(super) on_hover: Option<HoverFn>,
    pub(super) on_browse: Option<IdFn>,
    pub(super) on_remove: Option<IdFn>,
    pub(super) on_retry: Option<IdFn>,
    pub(super) max_files: Option<usize>,
    pub(super) max_file_size: Option<u64>,
}

impl<'a> Upload<'a> {
    pub fn new(key: impl Into<String>, files: &'a [UploadFile]) -> Self {
        Self {
            key: key.into(),
            files,
            title: None,
            hint: None,
            accept: None,
            multiple: true,
            disabled: false,
            dragging: false,
            pick: false,
            height: 140.0,
            on_drop: None,
            on_hover: None,
            on_browse: None,
            on_remove: None,
            on_retry: None,
            max_files: None,
            max_file_size: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Accepted file extensions without dots (e.g. `["png", "pdf"]`); drops of other files are rejected.
    pub fn accept(mut self, extensions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.accept = Some(extensions.into_iter().map(|e| e.into().trim_start_matches('.').to_lowercase()).collect());
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the drop zone while an external drag hovers it (from app state).
    pub fn dragging(mut self, dragging: bool) -> Self {
        self.dragging = dragging;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(96.0);
        self
    }

    /// Maximum number of files before the list shows a validation warning.
    pub fn max_files(mut self, max: usize) -> Self {
        self.max_files = Some(max);
        self
    }

    /// Maximum individual file size in bytes; larger files show an inline warning.
    pub fn max_file_size(mut self, bytes: u64) -> Self {
        self.max_file_size = Some(bytes);
        self
    }

    /// Called with the dropped file paths; set `.accepts_extensions` automatically from `accept`.
    pub fn on_drop<S: 'static>(mut self, f: impl Fn(&mut S, &[PathBuf], &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_drop = Some(Rc::new(move |paths: Vec<PathBuf>| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, &paths, tx))
        }));
        self
    }

    /// Called with the hover state while files are dragged over the zone.
    pub fn on_drag_hover<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_hover = Some(Rc::new(move |over: bool| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, over, tx))
        }));
        self
    }

    /// Shows the browse button and opens the system file dialog on press (single or multiple
    /// selection per [`Upload::multiple`], filtered by [`Upload::accept`]); chosen paths are
    /// delivered to [`Upload::on_drop`]. [`Upload::on_browse`] overrides this with a custom handler.
    pub fn pick(mut self) -> Self {
        self.pick = true;
        self
    }

    /// Called when the browse button is pressed (open a file picker in the app).
    pub fn on_browse<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_browse = Some(Rc::new(move |_: &str, acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_remove = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn on_retry<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_retry = Some(Rc::new(move |id: &str, acts: &mut Acts| {
            let f = f.clone();
            let id = id.to_owned();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| f(s, &id, tx));
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let accent = if self.dragging { c.accent } else if self.disabled { c.border_disabled } else { c.border_strong };
        let mut zone = col()
            .key(format!("{}-dropzone", self.key))
            .w_full()
            .h(self.height)
            .center()
            .gap(6.0)
            .padding(16.0)
            .radius(t.radius.lg)
            .fill(if self.dragging { c.accent_soft } else { c.surface })
            .border(1.5, accent)
            .border_dash(6.0, 4.0)
            .role("group")
            .label(t.labels.upload.clone())
            .child(
                el()
                    .size(40.0, 40.0)
                    .center()
                    .radius(Radius::FULL)
                    .fill(if self.dragging { c.accent_soft_hover } else { c.surface_sunken })
                    .a11y_hidden()
                    .child(glyph(&rune_icons::UPLOAD, 18.0, if self.dragging { c.text_accent } else { c.text_muted })),
            )
            .child(
                text(self.title.clone().unwrap_or_else(|| t.labels.drop_files.clone()))
                    .font(t.typography.ui_strong)
                    .color(if self.disabled { c.text_disabled } else { c.text }),
            );
        if let Some(hint) = &self.hint {
            zone = zone.child(text(hint.clone()).font(t.typography.caption).color(c.text_subtle));
        }
        if self.on_browse.is_some() || self.pick {
            let mut acts = Acts::new();
            if !self.disabled {
                if let Some(browse) = &self.on_browse {
                    browse("", &mut acts);
                } else {
                    let drop_factory = self.on_drop.clone();
                    let multiple = self.multiple;
                    let filters = if let Some(accept) = &self.accept {
                        let label = accept.iter().map(|e| e.to_uppercase()).collect::<Vec<_>>().join(", ");
                        vec![(label, accept.clone())]
                    } else {
                        Vec::new()
                    };
                    let options = rune::FileDialogOptions { title: t.labels.pick_files.clone(), filters, ..Default::default() };
                    acts.press_tx_any(move |tx: &mut Tx| {
                        let drop_factory = drop_factory.clone();
                        if multiple {
                            let options = options.clone();
                            tx.open_files_erased(options, move |state, result, tx| {
                                if let Ok(Some(paths)) = result && let Some(f) = &drop_factory {
                                    f(paths).call(state, tx);
                                }
                            });
                        } else {
                            let options = options.clone();
                            tx.open_file_erased(options, move |state, result, tx| {
                                if let Ok(Some(path)) = result && let Some(f) = &drop_factory {
                                    f(vec![path]).call(state, tx);
                                }
                            });
                        }
                    });
                }
            }
            let mut button = row()
                .key(format!("{}-browse", self.key))
                .role("button")
                .label(t.labels.browse.clone())
                .h(28.0)
                .px(12.0)
                .center()
                .radius(t.radius.md)
                .fill(c.surface)
                .border(1.0, c.border)
                .child(text(t.labels.browse.clone()).font(t.typography.small_strong).color(if self.disabled { c.text_disabled } else { c.text }));
            if !self.disabled {
                button = button.hover_fill(c.surface_hover);
            }
            zone = zone.child(acts.apply(button.focusable(!self.disabled).press_on_return(), !self.disabled));
        }
        if !self.disabled {
            if let Some(drop_factory) = self.on_drop.clone() {
                let multiple = self.multiple;
                let handler = rune::DropFilesHandler::from_erased(move |state: StateAccess<'_>, paths: &[PathBuf], tx: &mut Tx| {
                    let paths: Vec<PathBuf> = if multiple { paths.to_vec() } else { paths.iter().take(1).cloned().collect() };
                    drop_factory(paths).call(state, tx);
                });
                zone = zone.on_drop_files_handler(handler);
            }
            if let Some(hover_factory) = self.on_hover.clone() {
                let handler = rune::BoolHandler::from_erased(move |state: StateAccess<'_>, over: bool, tx: &mut Tx| {
                    hover_factory(over).call(state, tx);
                });
                zone = zone.on_drop_hover_handler(handler);
            }
        }
        if let Some(accept) = &self.accept {
            let owned: Vec<String> = accept.clone();
            zone = zone.accepts_files(move |path| {
                path.extension().and_then(|e| e.to_str()).is_some_and(|ext| owned.iter().any(|a| a == &ext.to_lowercase()))
            });
        }
        let mut root = col().key(self.key.clone()).w_full().gap(10.0).child(zone);
        if let Some(max) = self.max_files.filter(|max| self.files.len() > *max) {
            root = root.child(
                text(t.labels.upload_too_many.replace("{n}", &max.to_string()))
                    .key(format!("{}-too-many", self.key))
                    .font(t.typography.caption)
                    .color(c.danger.fg)
                    .live_region(rune::LiveRegion::Assertive),
            );
        }
        if !self.files.is_empty() {
            let mut list = col().key("files").w_full().gap(6.0);
            for file in self.files {
                let mut row_el = row()
                    .key(format!("{}-file-{}", self.key, key_slug(&file.id)))
                    .w_full()
                    .min_h(48.0)
                    .px(12.0)
                    .py(8.0)
                    .gap(10.0)
                    .items_center()
                    .radius(t.radius.md)
                    .fill(c.surface)
                    .border(1.0, c.border_subtle)
                    .child(glyph(&rune_icons::FILE_TEXT, 16.0, c.text_muted));
                let mut info = col().key("info").grow(1.0).min_w(0.0).gap(4.0);
                info = info.child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(text(file.name.clone()).font(t.typography.ui).color(c.text).grow(1.0).truncate())
                        .child(text(file.size.clone().unwrap_or_default()).font(t.typography.caption).color(c.text_subtle)),
                );
                match &file.status {
                    UploadStatus::Uploading(progress) => {
                        info = info.child(Progress::new(Some(progress.clamp(0.0, 1.0))).height(4.0).build(t));
                    }
                    UploadStatus::Error(message) => {
                        let mut error_row = row()
                            .gap(6.0)
                            .items_center()
                            .child(text(message.clone()).font(t.typography.caption).color(c.danger.fg).grow(1.0).truncate());
                        if let Some(retry) = &self.on_retry {
                            let mut acts = Acts::new();
                            if !self.disabled {
                                retry(&file.id, &mut acts);
                            }
                            let mut button = row()
                                .key(format!("{}-retry-{}", self.key, key_slug(&file.id)))
                                .role("button")
                                .label(t.labels.retry.clone())
                                .h(22.0)
                                .px(8.0)
                                .center()
                                .radius(t.radius.xs)
                                .child(
                                    text(t.labels.retry.clone())
                                        .font(t.typography.caption)
                                        .color(if self.disabled { c.text_disabled } else { c.text_accent }),
                                );
                            if !self.disabled {
                                button = button.hover_fill(c.surface_hover);
                            }
                            button = acts.apply(button.focusable(!self.disabled).press_on_return(), !self.disabled);
                            if self.disabled {
                                button = button.disabled(true);
                            }
                            error_row = error_row.child(button);
                        }
                        info = info.child(error_row);
                    }
                    UploadStatus::Done => {
                        info = info.child(
                            row()
                                .gap(4.0)
                                .items_center()
                                .child(glyph(&rune_icons::CHECK_CIRCLE, 12.0, c.success.fg))
                                .child(text(t.labels.uploaded.clone()).font(t.typography.caption).color(c.success.fg)),
                        );
                    }
                    UploadStatus::Queued => {
                        info = info.child(text(t.labels.queued.clone()).font(t.typography.caption).color(c.text_subtle));
                    }
                }
                if let (Some(bytes), Some(limit)) = (file.bytes, self.max_file_size) && bytes > limit {
                    info = info.child(
                        text(fill_template(&t.labels.upload_too_large, &[("{size}", &format_bytes(limit))]))
                            .key(format!("{}-too-large-{}", self.key, key_slug(&file.id)))
                            .font(t.typography.caption)
                            .color(c.danger.fg)
                            .live_region(rune::LiveRegion::Polite),
                    );
                    row_el = row_el.border(1.0, c.danger.solid);
                }
                row_el = row_el.child(info);
                if let Some(remove) = &self.on_remove {
                    let mut acts = Acts::new();
                    if !self.disabled {
                        remove(&file.id, &mut acts);
                    }
                    let button = IconButton::new(&rune_icons::X)
                        .label(format!("{} {}", t.labels.remove_file, file.name))
                        .variant(IconButtonVariant::Ghost)
                        .size(ControlSize::Small)
                        .disabled(self.disabled)
                        .with_acts(acts)
                        .build(t)
                        .key(format!("{}-remove-{}", self.key, key_slug(&file.id)));
                    row_el = row_el.child(button);
                }
                list = list.child(row_el);
            }
            root = root.child(list);
        }
        root
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let value = bytes as f64;
    if value >= MB {
        format!("{:.1} MB", value / MB)
    } else if value >= KB {
        format!("{:.0} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}
