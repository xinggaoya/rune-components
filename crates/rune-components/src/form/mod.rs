//! Form container, items, repeatable lists and validation.

#[allow(clippy::module_inception)]
mod form;
mod rule;
mod state;

pub use form::{Form, FormActions, FormFooter, FormItem, FormList};
pub use rule::{FieldError, FieldValue, FormValues, Rule, validate_rules};
pub use state::{FormState, ValidateOn};
