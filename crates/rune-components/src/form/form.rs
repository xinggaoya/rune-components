//! Form container, form item, action bar and repeatable field list.

use std::rc::Rc;

use rune::{El, Tx, col, el, row, text};
use rune_headless::Acts;
use rune_tokens::Theme;

use super::rule::{validate_rules, FieldError, FieldValue, FormValues, Rule};
use super::state::FormState;
use crate::button::{Button, ButtonVariant, IconButton, IconButtonVariant};

/// One labelled field inside a [`Form`].
pub struct FormItem {
    name: String,
    label: String,
    required: bool,
    help: Option<String>,
    rules: Vec<Rule>,
    value: FieldValue,
    control: Option<El>,
}

impl FormItem {
    pub fn new(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            required: false,
            help: None,
            rules: Vec::new(),
            value: FieldValue::Text(String::new()),
            control: None,
        }
    }

    /// Shows a required marker and is used by [`Rule::required`] only when no explicit rules are set.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Help text shown under the control while there is no error.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Validation rules run in order on submit (and by the app through [`FormState`]).
    pub fn rules(mut self, rules: impl IntoIterator<Item = Rule>) -> Self {
        self.rules = rules.into_iter().collect();
        self
    }

    pub fn rule(mut self, rule: Rule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Current value from application state, validated on submit.
    pub fn value(mut self, value: impl Into<FieldValue>) -> Self {
        self.value = value.into();
        self
    }

    /// The input control. Mark it invalid with `state.is_invalid(name)`; the error message is
    /// rendered by the form item from [`FormState`].
    pub fn control(mut self, control: El) -> Self {
        self.control = Some(control);
        self
    }
}

/// Footer buttons for a [`Form`]. The submit button validates every item and calls the form's
/// `on_submit` only when all rules pass.
pub struct FormActions {
    submit_label: String,
    cancel_label: Option<String>,
    on_cancel: Option<Rc<dyn Fn(&mut Acts)>>,
    submit_key: Option<String>,
    cancel_key: Option<String>,
    disabled: bool,
    loading: bool,
}

impl FormActions {
    pub fn new(submit_label: impl Into<String>) -> Self {
        Self {
            submit_label: submit_label.into(),
            cancel_label: None,
            on_cancel: None,
            submit_key: None,
            cancel_key: None,
            disabled: false,
            loading: false,
        }
    }

    /// Adds a ghost cancel button wired to `f`.
    pub fn cancel<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.cancel_label = Some(label.into());
        self.on_cancel = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    /// Adds a cancel button without a handler.
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    pub fn submit_key(mut self, key: impl Into<String>) -> Self {
        self.submit_key = Some(key.into());
        self
    }

    pub fn cancel_key(mut self, key: impl Into<String>) -> Self {
        self.cancel_key = Some(key.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

/// Footer of a `Form`: custom content or built-in [`FormActions`].
pub enum FormFooter {
    Custom(El),
    Actions(FormActions),
}

/// Form container: lays out [`FormItem`]s, validates them on submit, shows a live error summary
/// and focuses the first invalid field.
///
/// ```ignore
/// Form::new("signup", &s.form, |s: &mut App| &mut s.form)
///     .on_submit(|s: &mut App, tx: &mut Tx| s.submit_signup(tx))
///     .child(
///         FormItem::new("email", "Email")
///             .required(true)
///             .help("We only use this for receipts.")
///             .rules([Rule::required(), Rule::email()])
///             .value(FieldValue::text(s.email.text.clone()))
///             .control(
///                 TextInput::new(&s.email)
///                     .label("Email")
///                     .invalid(s.form.is_invalid("email"))
///                     .on_edit(|s: &mut App| &mut s.email)
///                     .build(&theme),
///             ),
///     )
///     .footer(FormActions::new("Create account").cancel("Cancel", |s: &mut App| s.cancel()))
///     .build(&theme)
/// ```
pub struct Form<'a, S: 'static> {
    key: &'a str,
    state: &'a FormState,
    access: fn(&mut S) -> &mut FormState,
    items: Vec<FormItem>,
    footer: Option<FormFooter>,
    on_submit: Option<Rc<dyn Fn(&mut S, &mut Tx)>>,
    width: Option<f32>,
}

impl<'a, S: 'static> Form<'a, S> {
    pub fn new(key: &'a str, state: &'a FormState, access: fn(&mut S) -> &mut FormState) -> Self {
        Self { key, state, access, items: Vec::new(), footer: None, on_submit: None, width: None }
    }

    /// Called after validation succeeds when the built-in submit button is pressed.
    pub fn on_submit(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }

    pub fn child(mut self, item: FormItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = FormItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Custom footer (the app wires its own submit button) or [`FormActions`] for a built-in one.
    pub fn footer(mut self, footer: impl Into<FormFooter>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Fixes the form width in points; unset fills the parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let form_key = self.key.to_owned();
        let labels = t.labels.clone();
        let access = self.access;
        let on_submit = self.on_submit.clone();
        let state = self.state;

        let mut fields: Vec<(String, FieldValue, Vec<Rule>)> = Vec::with_capacity(self.items.len());
        let mut values = FormValues::new();
        for item in &self.items {
            let mut rules = item.rules.clone();
            if item.required && !rules.iter().any(|r| r.code() == "required") {
                rules.insert(0, Rule::required());
            }
            fields.push((item.name.clone(), item.value.clone(), rules));
            values.insert(item.name.clone(), item.value.clone());
        }

        let mut submit_acts = Acts::new();
        {
            let fields = fields.clone();
            let values = values.clone();
            let key = form_key.clone();
            let labels = labels.clone();
            let on_submit = on_submit.clone();
            submit_acts.press_tx(move |s: &mut S, tx: &mut Tx| {
                let form = access(s);
                form.begin_submit();
                let mut first_invalid: Option<String> = None;
                let mut results: Vec<(String, Option<FieldError>)> = Vec::with_capacity(fields.len());
                for (name, value, rules) in &fields {
                    let error = validate_rules(rules, value, &values, &labels);
                    if error.is_some() && first_invalid.is_none() {
                        first_invalid = Some(name.clone());
                    }
                    results.push((name.clone(), error));
                }
                for (name, error) in results {
                    form.set_error(&name, error);
                }
                if let Some(name) = first_invalid {
                    let target = format!("{key}-field-{name}");
                    tx.focus(target.clone(), true);
                    tx.scroll_into_view(target);
                } else {
                    form.submitting = true;
                    if let Some(f) = &on_submit {
                        f(s, tx);
                    }
                }
            });
        }

        let mut children: Vec<El> = self.items.into_iter().map(|item| render_item(t, state, &form_key, item)).collect();

        let error_count = state.error_count();
        if state.submit_count > 0 && error_count > 0 {
            let msg = labels.form_error_summary.replace("{n}", &error_count.to_string());
            children.push(
                el()
                    .key("form-summary")
                    .w_full()
                    .padding(10.0)
                    .radius(t.radius.md)
                    .fill(c.danger.bg)
                    .border(1.0, c.danger.border)
                    .child(
                        text(msg)
                            .font(t.typography.small_strong)
                            .color(c.danger.fg)
                            .live_region(rune::LiveRegion::Assertive),
                    ),
            );
        }

        match self.footer {
            Some(FormFooter::Custom(footer)) => children.push(footer),
            Some(FormFooter::Actions(actions)) => {
                children.push(render_actions(t, &form_key, actions, submit_acts, state.submitting))
            }
            None => {}
        }

        let mut root = col().key(form_key).w_full().gap(t.spacing.lg).children(children);
        if let Some(width) = self.width {
            root = root.w(width);
        }
        root
    }
}

impl From<El> for FormFooter {
    fn from(el: El) -> Self {
        FormFooter::Custom(el)
    }
}

impl From<FormActions> for FormFooter {
    fn from(actions: FormActions) -> Self {
        FormFooter::Actions(actions)
    }
}

fn render_actions(t: &Theme, form_key: &str, actions: FormActions, submit_acts: Acts, submitting: bool) -> El {
    let locked = actions.disabled || actions.loading || submitting;
    let mut bar = row().key("form-actions").w_full().gap(8.0).items_center().justify_end();
    if let Some(label) = actions.cancel_label {
        let mut acts = Acts::new();
        if !locked
            && let Some(on_cancel) = &actions.on_cancel {
                on_cancel(&mut acts);
            }
        let key = actions.cancel_key.unwrap_or_else(|| format!("{form_key}-cancel"));
        bar = bar.child(
            Button::new(label)
                .variant(ButtonVariant::Ghost)
                .disabled(locked)
                .with_acts(acts)
                .build(t)
                .key(key),
        );
    }
    let key = actions.submit_key.unwrap_or_else(|| format!("{form_key}-submit"));
    bar = bar.child(
        Button::new(actions.submit_label)
            .variant(ButtonVariant::Primary)
            .disabled(actions.disabled || submitting)
            .loading(actions.loading || submitting)
            .with_acts(submit_acts)
            .build(t)
            .key(key),
    );
    bar
}

fn render_item(t: &Theme, state: &FormState, form_key: &str, item: FormItem) -> El {
    let c = &t.colors;
    let error = state.visible_error(&item.name).map(str::to_owned);
    let described = if error.is_some() {
        Some("error")
    } else if item.help.is_some() {
        Some("help")
    } else {
        None
    };
    let mut root = col().key(format!("{form_key}-field-{}", item.name)).w_full().gap(6.0);
    let mut label_row = row().key("label-row").w_full().gap(3.0).items_center();
    label_row = label_row.child(
        text(item.label.clone())
            .key("label")
            .font(t.typography.label)
            .color(if error.is_some() { c.danger.fg } else { c.text }),
    );
    if item.required {
        label_row = label_row.child(text("*").font(t.typography.label).color(c.danger.fg).a11y_hidden());
    }
    root = root.child(label_row);
    if let Some(control) = item.control {
        let mut control = control.labelled_by("label").invalid(error.is_some()).required(item.required);
        if let Some(id) = described {
            control = control.described_by(id);
        }
        root = root.child(control);
    }
    if let Some(error) = error {
        root = root.child(
            text(error)
                .key("error")
                .font(t.typography.small)
                .color(c.danger.fg)
                .wrap()
                .live_region(rune::LiveRegion::Assertive),
        );
    } else if let Some(help) = item.help {
        root = root.child(text(help).key("help").font(t.typography.small).color(c.text_muted).wrap());
    }
    root
}

/// Repeatable group of field rows (array fields) with add / remove actions and row-level errors.
///
/// Errors for row `i` are read from [`FormState`] under the key `"{name}[{i}]"`.
pub struct FormList<'a> {
    name: String,
    label: Option<String>,
    state: &'a FormState,
    min_rows: usize,
    rows: Vec<El>,
    add_label: Option<String>,
    remove_label: Option<String>,
    on_add: Option<Rc<dyn Fn(&mut Acts)>>,
    on_remove: Option<Rc<dyn Fn(usize, &mut Acts)>>,
    key: Option<String>,
}

impl<'a> FormList<'a> {
    pub fn new(name: impl Into<String>, state: &'a FormState) -> Self {
        Self {
            name: name.into(),
            label: None,
            state,
            min_rows: 1,
            rows: Vec::new(),
            add_label: None,
            remove_label: None,
            on_add: None,
            on_remove: None,
            key: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Minimum number of rows kept before remove buttons disappear (default 1).
    pub fn min_rows(mut self, min_rows: usize) -> Self {
        self.min_rows = min_rows.max(1);
        self
    }

    /// Appends one row's control(s).
    pub fn row(mut self, row: El) -> Self {
        self.rows.push(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = El>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Adds an "Add" button that calls `f`; its label defaults to `theme.labels.add`.
    pub fn on_add<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_add = Some(Rc::new(move |acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s));
        }));
        self
    }

    /// Shows a remove button on each row while more than [`FormList::min_rows`] rows remain.
    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_remove = Some(Rc::new(move |index: usize, acts: &mut Acts| {
            let f = f.clone();
            acts.press(move |s: &mut S| f(s, index));
        }));
        self
    }

    pub fn add_label(mut self, label: impl Into<String>) -> Self {
        self.add_label = Some(label.into());
        self
    }

    pub fn remove_label(mut self, label: impl Into<String>) -> Self {
        self.remove_label = Some(label.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.colors;
        let name = self.name.clone();
        let mut list = col().key(self.key.unwrap_or_else(|| format!("{name}-list"))).w_full().gap(8.0);
        if let Some(label) = &self.label {
            list = list
                .child(text(label.clone()).font(t.typography.label).color(c.text))
                .role("group")
                .label(label.clone());
        }
        let row_count = self.rows.len();
        for (i, row_el) in self.rows.into_iter().enumerate() {
            let mut line = row().key(format!("{name}-row-{i}")).w_full().gap(8.0).items_center().child(row_el.grow(1.0));
            if let Some(on_remove) = &self.on_remove
                && row_count > self.min_rows {
                    let mut acts = Acts::new();
                    on_remove(i, &mut acts);
                    let label = self.remove_label.clone().unwrap_or_else(|| t.labels.remove.clone());
                    line = line.child(
                        IconButton::new(&rune_icons::TRASH)
                            .label(label)
                            .variant(IconButtonVariant::Danger)
                            .with_acts(acts)
                            .build(t)
                            .key(format!("{name}-row-{i}-remove")),
                    );
                }
            list = list.child(line);
            let row_key = format!("{name}[{i}]");
            if let Some(error) = self.state.visible_error(&row_key) {
                list = list.child(
                    text(error.to_owned())
                        .key(format!("{name}-row-{i}-error"))
                        .font(t.typography.small)
                        .color(c.danger.fg)
                        .wrap()
                        .live_region(rune::LiveRegion::Assertive),
                );
            }
        }
        if let Some(on_add) = &self.on_add {
            let mut acts = Acts::new();
            on_add(&mut acts);
            let label = self.add_label.clone().unwrap_or_else(|| t.labels.add.clone());
            list = list.child(
                row().key("add-row").w_full().child(
                    Button::new(label)
                        .variant(ButtonVariant::Soft)
                        .icon(&rune_icons::PLUS)
                        .size(rune_tokens::ControlSize::Small)
                        .with_acts(acts)
                        .build(t)
                        .key(format!("{name}-add")),
                ),
            );
        }
        list
    }
}
