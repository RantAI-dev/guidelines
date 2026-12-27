use std::fmt::Display;
use std::ops::RangeInclusive;

use crate::{ApiResult, AppError, FieldError};

/// Collects every bad field of a request, so the caller sees them all at once. A field is named by
/// its JSON name.
///
/// ```ignore
/// let mut check = Check::new();
/// let name = check.text("name", &self.name, 1..=120);
/// check.range("quantity", self.quantity, 1..=999);
/// check.finish()?;
/// ```
#[derive(Debug, Default)]
pub struct Check {
    errors: Vec<FieldError>,
}

impl Check {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The text without the spaces around it, whose length in characters must be in `length`.
    pub fn text(&mut self, field: &str, value: &str, length: RangeInclusive<usize>) -> String {
        let value = value.trim();
        if !length.contains(&value.chars().count()) || value.contains('\0') {
            let (min, max) = (length.start(), length.end());
            self.fail(field, format!("Use {min} to {max} characters."));
        }
        value.to_owned()
    }

    pub fn range<N: PartialOrd + Display>(
        &mut self,
        field: &str,
        value: N,
        range: RangeInclusive<N>,
    ) {
        if !range.contains(&value) {
            let (min, max) = (range.start(), range.end());
            self.fail(field, format!("Use a value from {min} to {max}."));
        }
    }

    /// A rule of your own: `check.that("endsAt", ends > starts, "Use a time after startsAt.")`.
    pub fn that(&mut self, field: &str, is_ok: bool, message: &str) {
        if !is_ok {
            self.fail(field, message.to_owned());
        }
    }

    pub fn finish(self) -> ApiResult<()> {
        if self.errors.is_empty() {
            return Ok(());
        }
        Err(AppError::fields(self.errors))
    }

    fn fail(&mut self, field: &str, message: String) {
        self.errors
            .push(FieldError::new(format!("/{field}"), message));
    }
}
