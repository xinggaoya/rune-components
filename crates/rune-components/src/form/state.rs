//! Form validation state: per-field errors, touched flags and submit tracking.

use std::collections::{HashMap, HashSet};

use rune_tokens::Labels;

use super::rule::{validate_rules, FieldError, FieldValue, FormValues, Rule};

/// When a field's rules run by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidateOn {
    /// On blur; once a field shows an error, revalidate on change ([`FormState::revalidate_field`]).
    #[default]
    Blur,
    /// On every change.
    Change,
    /// Only when the form is submitted.
    Submit,
}

/// Validation state owned by the application and shared by a [`super::Form`] and its fields.
#[derive(Clone, Debug, Default)]
pub struct FormState {
    pub validate_on: ValidateOn,
    errors: HashMap<String, Vec<FieldError>>,
    touched: HashSet<String>,
    /// Number of submit attempts so far; errors stay hidden until the first attempt or a blur.
    pub submit_count: u32,
    /// True between a valid submit and [`FormState::finish_submit`].
    pub submitting: bool,
}

impl FormState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Default validation timing for fields using [`FormState::revalidate_field`].
    pub fn validate_on(mut self, on: ValidateOn) -> Self {
        self.validate_on = on;
        self
    }

    /// All errors currently stored for `name`.
    pub fn errors_for(&self, name: &str) -> &[FieldError] {
        self.errors.get(name).map(Vec::as_slice).unwrap_or(&[])
    }

    /// First stored error message for `name`, whether visible or not.
    pub fn error_for(&self, name: &str) -> Option<&str> {
        self.errors.get(name).and_then(|errors| errors.first()).map(|e| e.message.as_str())
    }

    /// Whether `name` has a stored error.
    pub fn has_error(&self, name: &str) -> bool {
        self.errors.get(name).is_some_and(|errors| !errors.is_empty())
    }

    /// Whether `name`'s error should be displayed: it has an error and was blurred or submitted.
    pub fn shows_error(&self, name: &str) -> bool {
        self.has_error(name) && (self.touched.contains(name) || self.submit_count > 0)
    }

    /// First error message for `name` when it should be displayed.
    pub fn visible_error(&self, name: &str) -> Option<&str> {
        if self.shows_error(name) { self.error_for(name) } else { None }
    }

    /// True when `name` should be marked invalid in its control.
    pub fn is_invalid(&self, name: &str) -> bool {
        self.shows_error(name)
    }

    /// Number of fields with errors.
    pub fn error_count(&self) -> usize {
        self.errors.values().filter(|e| !e.is_empty()).count()
    }

    pub fn is_touched(&self, name: &str) -> bool {
        self.touched.contains(name)
    }

    /// Marks `name` as blurred / interacted with.
    pub fn touch(&mut self, name: &str) {
        self.touched.insert(name.to_owned());
    }

    /// Stores errors for `name` directly (for async or server-side validation). Stored errors
    /// become visible immediately even when the field was not blurred or the form not submitted.
    pub fn set_errors(&mut self, name: &str, errors: Vec<FieldError>) {
        if errors.is_empty() {
            self.errors.remove(name);
        } else {
            self.touched.insert(name.to_owned());
            self.errors.insert(name.to_owned(), errors);
        }
    }

    /// Stores a single error for `name`, or clears it with `None`.
    pub fn set_error(&mut self, name: &str, error: Option<FieldError>) {
        match error {
            Some(error) => self.set_errors(name, vec![error]),
            None => {
                self.errors.remove(name);
            }
        }
    }

    /// Clears errors and touched state for one field.
    pub fn clear_field(&mut self, name: &str) {
        self.errors.remove(name);
        self.touched.remove(name);
    }

    /// Clears all errors, touched flags and submit state.
    pub fn reset(&mut self) {
        self.errors.clear();
        self.touched.clear();
        self.submit_count = 0;
        self.submitting = false;
    }

    /// Records a submit attempt (shows all errors).
    pub fn begin_submit(&mut self) {
        self.submit_count = self.submit_count.saturating_add(1);
        self.submitting = false;
    }

    /// Ends a submit cycle: clears the submitting flag and re-enables submit.
    pub fn finish_submit(&mut self) {
        self.submitting = false;
    }

    fn run(&mut self, name: &str, value: &FieldValue, rules: &[Rule], values: &FormValues, labels: &Labels) -> bool {
        match validate_rules(rules, value, values, labels) {
            Some(error) => {
                self.set_errors(name, vec![error]);
                false
            }
            None => {
                self.errors.remove(name);
                true
            }
        }
    }

    /// Validates one field, marks it touched and stores the result. Returns `true` when valid.
    /// Under [`ValidateOn::Submit`] the field stays silent until the first submit attempt.
    pub fn validate_field(&mut self, name: &str, value: FieldValue, rules: &[Rule], labels: &Labels) -> bool {
        if self.validate_on == ValidateOn::Submit && self.submit_count == 0 {
            return validate_rules(rules, &value, &FormValues::new(), labels).is_none();
        }
        self.touch(name);
        self.run(name, &value, rules, &FormValues::new(), labels)
    }

    /// Like [`FormState::validate_field`] with the other form values available to `SameAs` rules.
    pub fn validate_field_in(
        &mut self,
        name: &str,
        value: FieldValue,
        rules: &[Rule],
        values: &FormValues,
        labels: &Labels,
    ) -> bool {
        if self.validate_on == ValidateOn::Submit && self.submit_count == 0 {
            return validate_rules(rules, &value, values, labels).is_none();
        }
        self.touch(name);
        self.run(name, &value, rules, values, labels)
    }

    /// Revalidates a field on change according to [`ValidateOn`] (default: only once the field
    /// was blurred, already shows an error, or the form has been submitted).
    pub fn revalidate_field(&mut self, name: &str, value: FieldValue, rules: &[Rule], labels: &Labels) -> bool {
        self.revalidate(name, &value, rules, &FormValues::new(), labels)
    }

    /// Like [`FormState::revalidate_field`] with the other form values available to `SameAs` rules.
    pub fn revalidate_field_in(
        &mut self,
        name: &str,
        value: FieldValue,
        rules: &[Rule],
        values: &FormValues,
        labels: &Labels,
    ) -> bool {
        self.revalidate(name, &value, rules, values, labels)
    }

    fn revalidate(
        &mut self,
        name: &str,
        value: &FieldValue,
        rules: &[Rule],
        values: &FormValues,
        labels: &Labels,
    ) -> bool {
        match self.validate_on {
            ValidateOn::Change => {
                self.touch(name);
                return self.run(name, value, rules, values, labels);
            }
            ValidateOn::Submit if self.submit_count == 0 => return true,
            ValidateOn::Submit => {}
            ValidateOn::Blur => {
                if !self.touched.contains(name) && self.submit_count == 0 && !self.has_error(name) {
                    return true;
                }
            }
        }
        self.run(name, value, rules, values, labels)
    }

    /// Validates a batch of fields as one form (values are shared across rules). Returns `true`
    /// when every field is valid and updates `submit_count`.
    pub fn validate_all(&mut self, fields: &[(&str, FieldValue, &[Rule])], labels: &Labels) -> bool {
        self.begin_submit();
        let values: FormValues = fields.iter().map(|(name, value, _)| ((*name).to_owned(), value.clone())).collect();
        let mut ok = true;
        for (name, value, rules) in fields {
            if !self.run(name, value, rules, &values, labels) {
                ok = false;
            }
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> Labels {
        Labels::default()
    }

    #[test]
    fn blur_validation_and_visible_errors() {
        let l = labels();
        let mut form = FormState::new();
        let rules = [Rule::required(), Rule::email()];
        assert!(!form.validate_field("email", FieldValue::text("nope"), &rules, &l));
        assert!(form.is_touched("email"));
        assert!(form.is_invalid("email"));
        assert!(form.visible_error("email").is_some());
        assert_eq!(form.error_count(), 1);

        // Fixing the value clears the error on revalidation.
        assert!(form.validate_field("email", FieldValue::text("ada@example.com"), &rules, &l));
        assert!(!form.is_invalid("email"));
        assert_eq!(form.error_count(), 0);
    }

    #[test]
    fn revalidate_waits_for_first_blur_or_submit() {
        let l = labels();
        let mut form = FormState::new();
        let rules = [Rule::min_len(3)];
        assert!(form.revalidate_field("name", FieldValue::text("a"), &rules, &l));
        assert!(!form.has_error("name"), "untouched fields stay silent on change");

        form.validate_field("name", FieldValue::text("a"), &rules, &l);
        assert!(form.has_error("name"));
        assert!(!form.revalidate_field("name", FieldValue::text("ab"), &rules, &l));
        assert!(form.revalidate_field("name", FieldValue::text("abc"), &rules, &l));
        assert!(!form.has_error("name"));
    }

    #[test]
    fn validate_all_records_every_error_and_tracks_submit() {
        let l = labels();
        let mut form = FormState::new();
        let fields = [
            ("name", FieldValue::text(""), &[Rule::required()][..]),
            ("email", FieldValue::text("bad"), &[Rule::email()][..]),
            ("age", FieldValue::number(16.0), &[Rule::min(18.0)][..]),
        ];
        assert!(!form.validate_all(&fields, &l));
        assert_eq!(form.submit_count, 1);
        assert_eq!(form.error_count(), 3);
        assert!(form.shows_error("name"));
        assert_eq!(form.errors_for("email")[0].code, "email");

        form.reset();
        assert_eq!(form.error_count(), 0);
        assert_eq!(form.submit_count, 0);
        assert!(form.visible_error("name").is_none());
    }

    #[test]
    fn submit_flag_lifecycle() {
        let mut form = FormState::new();
        form.begin_submit();
        form.submitting = true;
        form.finish_submit();
        assert!(!form.submitting);
        assert_eq!(form.submit_count, 1);
    }

    #[test]
    fn async_errors_are_visible_and_validate_on_modes_are_honored() {
        let l = labels();
        let mut form = FormState::new();
        form.set_error("username", Some(FieldError::new("taken", "Already taken.")));
        assert!(form.shows_error("username"));
        assert_eq!(form.visible_error("username"), Some("Already taken."));

        let rules = [Rule::min_len(3)];
        let mut change = FormState::new().validate_on(ValidateOn::Change);
        assert!(!change.revalidate_field("name", FieldValue::text("a"), &rules, &l));
        assert!(change.shows_error("name"));

        let mut submit = FormState::new().validate_on(ValidateOn::Submit);
        assert!(!submit.validate_field("name", FieldValue::text("a"), &rules, &l));
        assert!(!submit.has_error("name"), "submit mode stays silent before the first submit");
        assert!(submit.revalidate_field("name", FieldValue::text("a"), &rules, &l));
        assert!(!submit.has_error("name"));
    }
}
