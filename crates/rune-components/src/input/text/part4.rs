
use super::*;

impl<'a> SearchInput<'a> {
    pub fn new(edit: &'a TextEdit) -> Self {
        Self {
            edit,
            label: None,
            description: None,
            placeholder: None,
            size: ControlSize::Regular,
            width: None,
            shortcut: None,
            disabled: false,
            read_only: false,
            key: None,
            root_key: Rc::new(RefCell::new("search-input".to_owned())),
            edits: EditActs::new(),
            clear_act: None,
            change_list: None,
        }
    }

    /// Accessible name of the search box (defaults to `theme.labels.search`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    /// Accelerator hint shown at the trailing edge, e.g. `"cmd+k"`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        *self.root_key.borrow_mut() = key.clone();
        self.key = Some(key);
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static) -> Self {
        let f: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut TextEdit> = Rc::new(f);
        let lens = f.clone();
        self.edits.edit(move |s: &mut S| lens(s));
        let changes = listener_list::<S>(&self.change_list);
        self.change_list = Some(changes.clone());
        let root_key = self.root_key.clone();
        self.clear_act = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            f(s).clear();
            let scope = root_key.borrow().clone();
            tx.focus_in(scope, "input", false);
            for listener in changes.borrow().clone() {
                listener(s, tx);
            }
            tx.instant();
        }));
        self
    }

    /// Called on Return while the search box is focused.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.submit(f);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let listener: Rc<dyn Fn(&mut S, &mut Tx)> = Rc::new(f);
        register_change(&mut self.change_list, listener.clone());
        self.edits.change(move |s: &mut S, tx: &mut Tx| listener(s, tx));
        self
    }

    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.edits.blur(f);
        self
    }

    pub fn on_key<S: 'static>(mut self, f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static) -> Self {
        self.edits.key(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let key = self.key.unwrap_or_else(|| "search-input".to_owned());
        let trailing = self.shortcut.as_ref().map(|shortcut| {
            let hint = rune_headless::format_shortcut(shortcut);
            let side = t.field_height(self.size);
            row()
                .key("shortcut")
                .h((side - 10.0).max(16.0))
                .px(6.0)
                .center()
                .radius(t.radius.xs)
                .fill(c.surface_sunken)
                .border(1.0, c.border_subtle)
                .a11y_hidden()
                .child(text(hint).font(t.typography.caption).color(c.text_subtle))
        });
        let input = TextInput {
            edit: self.edit,
            label: Some(self.label.unwrap_or_else(|| t.labels.search.clone())),
            description: self.description,
            error: None,
            placeholder: self.placeholder.unwrap_or_else(|| t.labels.search_placeholder.clone()),
            size: self.size,
            width: self.width,
            leading: Some(Leading::Icon(&rune_icons::SEARCH)),
            trailing,
            clearable: true,
            clear_label: None,
            copyable: false,
            copy_label: None,
            on_copy: None,
            show_count: false,
            max_len: None,
            invalid: false,
            disabled: self.disabled,
            read_only: self.read_only,
            required: false,
            secure: false,
            style: None,
            key: None,
            root_key: Rc::new(RefCell::new(key.clone())),
            edits: self.edits,
            clear_act: self.clear_act,
            change_list: None,
        };
        input.build(t).key(key)
    }
}
