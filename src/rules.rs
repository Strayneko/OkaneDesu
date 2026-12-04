use laravel::validation::{Field, RuleError, ValidationRule};

use crate::banks;

/// A key from `banks::BANKS`, so emails and accounts only ever name a bank that has a reader.
pub struct KnownBank;

impl ValidationRule for KnownBank {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(key) if banks::find(key).is_some() => Ok(()),
            _ => Err(field.reject("The selected :attribute is not a supported bank.")),
        }
    }
}
