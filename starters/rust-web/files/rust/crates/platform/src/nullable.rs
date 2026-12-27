use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// A field of a request that must be sent and may be null, which is how a change clears a value. With
/// a plain `Option` a field the client forgot reads as null, and the change erases what was there.
///
/// ```ignore
/// #[schema(required, value_type = Option<Day>)]
/// expires_on: Nullable<Day>,
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nullable<T>(pub Option<T>);

impl<'de, T: DeserializeOwned> Deserialize<'de> for Nullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Asking for any value, not for an Option, is what makes serde refuse a missing field.
        match Value::deserialize(deserializer)? {
            Value::Null => Ok(Self(None)),
            value => T::deserialize(value)
                .map(|value| Self(Some(value)))
                .map_err(D::Error::custom),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Nullable;
    use crate::Day;

    #[derive(serde::Deserialize)]
    struct Body {
        on: Nullable<Day>,
    }

    fn is_set(body: &str) -> Option<bool> {
        let body: Body = serde_json::from_str(body).ok()?;
        Some(body.on.0.is_some())
    }

    #[test]
    fn null_is_a_value_and_a_missing_field_is_an_error() {
        assert_eq!(is_set(r#"{"on":"2026-11-11"}"#), Some(true));
        assert_eq!(is_set(r#"{"on":null}"#), Some(false));
        assert_eq!(is_set("{}"), None);
        assert_eq!(is_set(r#"{"on":"11 November"}"#), None);
    }
}
