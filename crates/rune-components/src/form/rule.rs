//! Field values, validation errors and built-in validation rules.

use std::collections::HashMap;
use std::rc::Rc;

use rune_tokens::Labels;

/// A field's value as seen by validation rules.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldValue {
    Text(String),
    Number(f64),
    Bool(bool),
    List(Vec<FieldValue>),
}

impl FieldValue {
    pub fn text(s: impl Into<String>) -> Self {
        FieldValue::Text(s.into())
    }

    pub fn number(n: f64) -> Self {
        FieldValue::Number(n)
    }

    pub fn bool(b: bool) -> Self {
        FieldValue::Bool(b)
    }

    pub fn list(items: impl IntoIterator<Item = FieldValue>) -> Self {
        FieldValue::List(items.into_iter().collect())
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            FieldValue::Text(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            FieldValue::Number(n) => Some(*n),
            FieldValue::Text(s) => s.trim().parse().ok(),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            FieldValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// True for empty text (after trimming), an empty list, or `Bool(false)`.
    pub fn is_empty(&self) -> bool {
        match self {
            FieldValue::Text(s) => s.trim().is_empty(),
            FieldValue::List(items) => items.is_empty(),
            FieldValue::Bool(b) => !b,
            FieldValue::Number(_) => false,
        }
    }

    /// Number of characters for text, items for a list, 0 otherwise.
    pub fn len(&self) -> usize {
        match self {
            FieldValue::Text(s) => s.chars().count(),
            FieldValue::List(items) => items.len(),
            _ => 0,
        }
    }
}

impl From<String> for FieldValue {
    fn from(s: String) -> Self {
        FieldValue::Text(s)
    }
}

impl From<&str> for FieldValue {
    fn from(s: &str) -> Self {
        FieldValue::Text(s.to_owned())
    }
}

impl From<f64> for FieldValue {
    fn from(n: f64) -> Self {
        FieldValue::Number(n)
    }
}

impl From<bool> for FieldValue {
    fn from(b: bool) -> Self {
        FieldValue::Bool(b)
    }
}

/// All field values of a form, keyed by field name. Used by cross-field rules (`SameAs`).
pub type FormValues = HashMap<String, FieldValue>;

/// One validation failure: a machine-readable `code` and a display `message`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    pub code: String,
    pub message: String,
}

impl FieldError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into() }
    }
}

type CustomCheck = Rc<dyn Fn(&FieldValue, &FormValues) -> bool>;
type PatternCheck = Rc<dyn Fn(&str) -> bool>;

#[derive(Clone)]
enum RuleKind {
    Required,
    MinLen(usize),
    MaxLen(usize),
    Email,
    Url,
    Min(f64),
    Max(f64),
    SameAs(String),
    Pattern { code: String, check: PatternCheck },
    Custom { code: String, check: CustomCheck },
}

/// A validation rule. Rules run in order and stop at the first failure.
///
/// ```ignore
/// let rules = [Rule::required(), Rule::min_len(8).message("Use at least 8 characters")];
/// ```
#[derive(Clone)]
pub struct Rule {
    kind: RuleKind,
    message: Option<String>,
}

fn template(template: &str, n: impl std::fmt::Display) -> String {
    template.replace("{n}", &n.to_string())
}

impl Rule {
    /// The value must not be empty.
    pub fn required() -> Self {
        Self { kind: RuleKind::Required, message: None }
    }

    /// Text must have at least `n` characters (lists: at least `n` items).
    pub fn min_len(n: usize) -> Self {
        Self { kind: RuleKind::MinLen(n), message: None }
    }

    /// Text must have at most `n` characters (lists: at most `n` items).
    pub fn max_len(n: usize) -> Self {
        Self { kind: RuleKind::MaxLen(n), message: None }
    }

    /// Text, when non-empty, must be an email address.
    pub fn email() -> Self {
        Self { kind: RuleKind::Email, message: None }
    }

    /// Text, when non-empty, must be an `http://` or `https://` URL.
    pub fn url() -> Self {
        Self { kind: RuleKind::Url, message: None }
    }

    /// Numeric value must be at least `min`.
    pub fn min(min: f64) -> Self {
        Self { kind: RuleKind::Min(min), message: None }
    }

    /// Numeric value must be at most `max`.
    pub fn max(max: f64) -> Self {
        Self { kind: RuleKind::Max(max), message: None }
    }

    /// Value must equal the value of the field named `other`.
    pub fn same_as(other: impl Into<String>) -> Self {
        Self { kind: RuleKind::SameAs(other.into()), message: None }
    }

    /// Text, when non-empty, must satisfy `check`. `code` identifies the failure.
    pub fn pattern(code: impl Into<String>, check: impl Fn(&str) -> bool + 'static) -> Self {
        Self { kind: RuleKind::Pattern { code: code.into(), check: Rc::new(check) }, message: None }
    }

    /// Custom predicate over the value and all form values. `code` identifies the failure.
    pub fn custom(
        code: impl Into<String>,
        check: impl Fn(&FieldValue, &FormValues) -> bool + 'static,
    ) -> Self {
        Self { kind: RuleKind::Custom { code: code.into(), check: Rc::new(check) }, message: None }
    }

    /// Overrides the default message of this rule.
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Machine-readable code used when this rule fails without a custom message.
    pub fn code(&self) -> &str {
        match &self.kind {
            RuleKind::Required => "required",
            RuleKind::MinLen(_) => "min_len",
            RuleKind::MaxLen(_) => "max_len",
            RuleKind::Email => "email",
            RuleKind::Url => "url",
            RuleKind::Min(_) => "min",
            RuleKind::Max(_) => "max",
            RuleKind::SameAs(_) => "same_as",
            RuleKind::Pattern { code, .. } | RuleKind::Custom { code, .. } => code,
        }
    }

    /// Checks this rule against `value`. `values` holds all form values for `SameAs`.
    /// Returns the first [`FieldError`] or `Ok(())`.
    pub fn validate(&self, value: &FieldValue, values: &FormValues, labels: &Labels) -> Result<(), FieldError> {
        let default_message = match &self.kind {
            RuleKind::Required => labels.error_required.clone(),
            RuleKind::MinLen(n) => template(&labels.error_min_len, n),
            RuleKind::MaxLen(n) => template(&labels.error_max_len, n),
            RuleKind::Email => labels.error_email.clone(),
            RuleKind::Url => labels.error_url.clone(),
            RuleKind::Min(n) => template(&labels.error_min, n),
            RuleKind::Max(n) => template(&labels.error_max, n),
            RuleKind::SameAs(other) => template(&labels.error_same_as, other),
            RuleKind::Pattern { .. } | RuleKind::Custom { .. } => labels.error_pattern.clone(),
        };
        let fail = |default: String| Err(FieldError::new(self.code().to_owned(), self.message.clone().unwrap_or(default)));
        match &self.kind {
            RuleKind::Required => {
                if value.is_empty() {
                    fail(default_message)
                } else {
                    Ok(())
                }
            }
            RuleKind::MinLen(n) => {
                if value.len() < *n {
                    fail(default_message)
                } else {
                    Ok(())
                }
            }
            RuleKind::MaxLen(n) => {
                if value.len() > *n {
                    fail(default_message)
                } else {
                    Ok(())
                }
            }
            RuleKind::Email => {
                let text = value.as_text().unwrap_or_default().trim();
                if text.is_empty() || is_email(text) {
                    Ok(())
                } else {
                    fail(default_message)
                }
            }
            RuleKind::Url => {
                let text = value.as_text().unwrap_or_default().trim();
                if text.is_empty() || is_url(text) {
                    Ok(())
                } else {
                    fail(default_message)
                }
            }
            RuleKind::Min(min) => match value.as_number() {
                Some(n) if n < *min => fail(default_message),
                _ => Ok(()),
            },
            RuleKind::Max(max) => match value.as_number() {
                Some(n) if n > *max => fail(default_message),
                _ => Ok(()),
            },
            RuleKind::SameAs(other) => {
                if values.get(other) != Some(value) {
                    return fail(default_message);
                }
                Ok(())
            }
            RuleKind::Pattern { check, .. } => {
                let text = value.as_text().unwrap_or_default();
                if text.is_empty() || check(text) {
                    Ok(())
                } else {
                    fail(default_message)
                }
            }
            RuleKind::Custom { check, .. } => {
                if check(value, values) {
                    Ok(())
                } else {
                    fail(default_message)
                }
            }
        }
    }
}

/// Runs `rules` in order and returns the first error, if any.
pub fn validate_rules(rules: &[Rule], value: &FieldValue, values: &FormValues, labels: &Labels) -> Option<FieldError> {
    for rule in rules {
        if let Err(error) = rule.validate(value, values, labels) {
            return Some(error);
        }
    }
    None
}

fn is_email(text: &str) -> bool {
    if text.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

fn is_url(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("https://").or_else(|| text.strip_prefix("http://")) else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty() && !host.contains(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> Labels {
        Labels::default()
    }

    #[test]
    fn required_and_length_rules() {
        let l = labels();
        let empty = FieldValue::text("  ");
        assert_eq!(Rule::required().validate(&empty, &FormValues::new(), &l).unwrap_err().code, "required");
        assert!(Rule::required().validate(&FieldValue::text("Ada"), &FormValues::new(), &l).is_ok());
        assert!(Rule::min_len(3).validate(&FieldValue::text("ab"), &FormValues::new(), &l).is_err());
        assert!(Rule::min_len(3).validate(&FieldValue::text("abc"), &FormValues::new(), &l).is_ok());
        assert!(Rule::max_len(3).validate(&FieldValue::text("abcd"), &FormValues::new(), &l).is_err());
        assert!(Rule::max_len(12).validate(&FieldValue::text("héllo wörld"), &FormValues::new(), &l).is_ok());
    }

    #[test]
    fn format_rules_skip_empty_values_but_reject_bad_ones() {
        let l = labels();
        let values = FormValues::new();
        for text in ["not-an-email", "a@b", "@b.com", "a b@c.com", "a@b@c.com"] {
            assert!(Rule::email().validate(&FieldValue::text(text), &values, &l).is_err(), "{text} should be rejected");
        }
        assert!(Rule::email().validate(&FieldValue::text("a@example.com"), &values, &l).is_ok());
        assert!(Rule::email().validate(&FieldValue::text(""), &values, &l).is_ok(), "empty values are left to required()");
        assert!(Rule::url().validate(&FieldValue::text(""), &values, &l).is_ok());
        assert!(Rule::url().validate(&FieldValue::text("ftp://x"), &values, &l).is_err());
        assert!(Rule::url().validate(&FieldValue::text("https://rune.dev/docs"), &values, &l).is_ok());
        assert!(Rule::pattern("slug", |s| s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
            .validate(&FieldValue::text("my-slug"), &values, &l)
            .is_ok());
        assert!(Rule::pattern("slug", |s| s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
            .validate(&FieldValue::text("bad slug"), &values, &l)
            .is_err());
    }

    #[test]
    fn numeric_same_as_and_custom_rules() {
        let l = labels();
        let values = FormValues::new();
        assert!(Rule::min(10.0).validate(&FieldValue::number(9.0), &values, &l).is_err());
        assert!(Rule::min(10.0).validate(&FieldValue::number(10.0), &values, &l).is_ok());
        assert!(Rule::max(5.0).validate(&FieldValue::number(6.0), &values, &l).is_err());

        let mut form = FormValues::new();
        form.insert("password".to_owned(), FieldValue::text("secret123"));
        assert!(Rule::same_as("password").validate(&FieldValue::text("secret123"), &form, &l).is_ok());
        assert!(Rule::same_as("password").validate(&FieldValue::text("other"), &form, &l).is_err());
        assert!(Rule::same_as("missing").validate(&FieldValue::text("secret123"), &form, &l).is_err());

        let custom = Rule::custom("even", |v, _| v.as_number().is_some_and(|n| n % 2.0 == 0.0)).message("Must be even.");
        assert_eq!(custom.validate(&FieldValue::number(3.0), &values, &l).unwrap_err().message, "Must be even.");
        assert!(custom.validate(&FieldValue::number(4.0), &values, &l).is_ok());
    }

    #[test]
    fn rules_short_circuit_on_first_error() {
        let l = labels();
        let rules = [Rule::required().message("first"), Rule::min_len(5).message("second")];
        let error = validate_rules(&rules, &FieldValue::text(""), &FormValues::new(), &l).unwrap();
        assert_eq!(error.message, "first");
    }
}
