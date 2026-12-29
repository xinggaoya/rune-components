//! Forms page: validated form, array fields, number inputs, select, multi-select and combobox.

use rune::{El, Tx, col, el, row, text};
use rune_components::{
    FieldValue, Form, FormActions, FormItem, FormList, NumberInput, Rule, Select, SelectOption, TextInput, Theme,
};
use rune_icons as ic;
use rune_tokens::Tone;

use crate::state::{State, ToastKind};
use crate::ui::{columns, page, panel};

const ROLES: [(&str, &str); 8] = [
    ("design", "Design"),
    ("engineering", "Engineering"),
    ("product", "Product"),
    ("marketing", "Marketing"),
    ("sales", "Sales"),
    ("support", "Support"),
    ("finance", "Finance"),
    ("legal", "Legal"),
];

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    page(
        t,
        "Forms",
        "Validated forms, repeatable fields, number inputs and searchable selectors.",
        vec![
            panel(t, "Account form", vec![account_form(s, t, layer)]),
            number_inputs(s, t),
        ],
    )
}

fn name_rules() -> Vec<Rule> {
    vec![Rule::min_len(2).message("Use at least 2 characters.")]
}

fn email_rules() -> Vec<Rule> {
    vec![Rule::email(), Rule::max_len(80)]
}

fn password_rules() -> Vec<Rule> {
    vec![Rule::min_len(8)]
}

fn account_form(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let labels = t.labels.clone();

    let name_l = labels.clone();
    let name_c = labels.clone();
    let name_input = TextInput::new(&s.form_name)
        .label("Full name")
        .placeholder("Ada Lovelace")
        .leading_icon(&ic::USER)
        .width(None)
        .invalid(s.form.is_invalid("name"))
        .on_edit(|s: &mut State| &mut s.form_name)
        .on_blur(move |s: &mut State, _: &mut Tx| {
            s.form.validate_field("name", FieldValue::text(s.form_name.text.clone()), &name_rules(), &name_l);
        })
        .on_change(move |s: &mut State, _: &mut Tx| {
            s.form.revalidate_field("name", FieldValue::text(s.form_name.text.clone()), &name_rules(), &name_c);
        })
        .build(t)
        .key("form-name");

    let email_l = labels.clone();
    let email_c = labels.clone();
    let email_input = TextInput::new(&s.form_email)
        .label("Email")
        .placeholder("name@example.com")
        .leading_icon(&ic::MAIL)
        .width(None)
        .invalid(s.form.is_invalid("email"))
        .on_edit(|s: &mut State| &mut s.form_email)
        .on_blur(move |s: &mut State, _: &mut Tx| {
            s.form.validate_field("email", FieldValue::text(s.form_email.text.clone()), &email_rules(), &email_l);
        })
        .on_change(move |s: &mut State, _: &mut Tx| {
            s.form.revalidate_field("email", FieldValue::text(s.form_email.text.clone()), &email_rules(), &email_c);
        })
        .build(t)
        .key("form-email");

    let password_l = labels.clone();
    let password_c = labels.clone();
    let password_input = TextInput::new(&s.form_password)
        .label("Password")
        .placeholder("At least 8 characters")
        .leading_icon(&ic::LOCK)
        .secure(true)
        .width(None)
        .invalid(s.form.is_invalid("password"))
        .on_edit(|s: &mut State| &mut s.form_password)
        .on_blur(move |s: &mut State, _: &mut Tx| {
            s.form.validate_field("password", FieldValue::text(s.form_password.text.clone()), &password_rules(), &password_l);
        })
        .on_change(move |s: &mut State, _: &mut Tx| {
            s.form.revalidate_field("password", FieldValue::text(s.form_password.text.clone()), &password_rules(), &password_c);
        })
        .build(t)
        .key("form-password");

    let role_select = Select::new(
        "form-role",
        ROLES.iter().map(|(value, label)| SelectOption::new(*value, *label)),
    )
    .label("Role")
    .selected(Some(s.form_role.as_str()))
    .open(s.form_role_open)
    .width(None)
    .on_toggle(|s: &mut State| s.form_role_open = !s.form_role_open)
    .on_close(|s: &mut State| s.form_role_open = false)
    .on_choose(|s: &mut State, value, _: &mut Tx| {
        s.form_role = value.to_owned();
        s.form_role_open = false;
    })
    .build(t, layer);

    let invites = FormList::new("invites", &s.form)
        .rows(s.invites.iter().enumerate().map(|(i, edit)| {
            TextInput::new(edit)
                .label(format!("Invite email {}", i + 1))
                .placeholder("teammate@example.com")
                .width(None)
                .on_edit(move |s: &mut State| &mut s.invites[i])
                .build(t)
                .key(format!("invite-{i}"))
        }))
        .on_add(|s: &mut State| s.invites.push(rune::TextEdit::new("")))
        .on_remove(|s: &mut State, index| {
            if index < s.invites.len() {
                s.invites.remove(index);
            }
        })
        .build(t)
        .key("invites-list");

    Form::new("signup", &s.form, |s: &mut State| &mut s.form)
        .on_submit(|s: &mut State, tx: &mut Tx| {
            s.form_done = true;
            s.form.finish_submit();
            s.toast = Some(ToastKind::Success);
            tx.instant();
        })
        .child(
            FormItem::new("name", "Full name")
                .required(true)
                .help("As it appears on invoices.")
                .rules([Rule::required(), Rule::min_len(2).message("Use at least 2 characters.")])
                .value(FieldValue::text(s.form_name.text.clone()))
                .control(name_input),
        )
        .child(
            FormItem::new("email", "Email")
                .required(true)
                .help("We only use this for receipts.")
                .rules([Rule::required(), Rule::email(), Rule::max_len(80)])
                .value(FieldValue::text(s.form_email.text.clone()))
                .control(email_input),
        )
        .child(
            FormItem::new("password", "Password")
                .required(true)
                .help("At least 8 characters.")
                .rules([Rule::required(), Rule::min_len(8)])
                .value(FieldValue::text(s.form_password.text.clone()))
                .control(password_input),
        )
        .child(
            FormItem::new("role", "Role")
                .value(FieldValue::text(s.form_role.clone()))
                .control(role_select),
        )
        .child(FormItem::new("invites", "Invite teammates").control(invites))
        .footer(
            FormActions::new("Create account")
                .cancel("Reset", |s: &mut State| {
                    s.form.reset();
                    s.form_done = false;
                    s.form_name.clear();
                    s.form_email.clear();
                    s.form_password.clear();
                })
                .submit_key("form-submit")
                .cancel_key("form-reset"),
        )
        .build(t)
        .key("signup-form")
        .pipe(|form| {
            if s.form_done {
                col()
                    .w_full()
                    .gap(12.0)
                    .child(
                        rune_components::Alert::new("Account created")
                            .tone(Tone::Success)
                            .description("Check your inbox for a confirmation link.")
                            .build(t)
                            .key("form-success"),
                    )
                    .child(form)
            } else {
                form
            }
        })
}

fn number_inputs(s: &State, t: &Theme) -> El {
    let quantity = NumberInput::new(&s.quantity)
        .label("Quantity")
        .min(1.0)
        .max(20.0)
        .step(1.0)
        .leading(el().child(text("×".to_owned()).font(t.typography.ui).color(t.colors.text_muted)))
        .on_edit(|s: &mut State| &mut s.quantity)
        .on_value(|s: &mut State, value, _: &mut Tx| {
            s.quantity.replace_text(format!("{value:.0}"));
        })
        .key("qty-input")
        .build(t);

    let price = NumberInput::new(&s.price)
        .label("Unit price")
        .min(0.0)
        .max(999.99)
        .step(0.5)
        .precision(2)
        .leading(el().child(text("$".to_owned()).font(t.typography.ui).color(t.colors.text_muted)))
        .on_edit(|s: &mut State| &mut s.price)
        .on_value(|s: &mut State, value, _: &mut Tx| {
            s.price.replace_text(format!("{value:.2}"));
        })
        .key("price-input")
        .build(t);

    let disabled = NumberInput::new(&s.disabled_text)
        .label("Disabled")
        .disabled(true)
        .leading(el().child(text("$".to_owned()).font(t.typography.ui).color(t.colors.text_disabled)))
        .key("disabled-number")
        .build(t);

    let qty: f64 = s.quantity.text.trim().parse().unwrap_or(0.0);
    let unit_price: f64 = s.price.text.trim().parse().unwrap_or(0.0);
    let total = qty * unit_price;

    col().grow(1.0).child(panel(
        t,
        "Number input",
        vec![
            columns(quantity, price),
            disabled,
            row().items_center().gap(8.0).child(
                text(format!("Total: ${total:.2}"))
                    .font(t.typography.small_strong)
                    .color(t.colors.text)
                    .key("qty-total"),
            ),
        ],
    ))
}


trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}
