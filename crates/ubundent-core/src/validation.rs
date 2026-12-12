//! Validation utilities for UBUNDENT.

use crate::error::{CoreError, CoreResult};
use std::fmt;

/// Validation result with collected errors.
#[derive(Debug, Default, Clone)]
pub struct ValidationResult {
    errors: Vec<ValidationError>,
}

impl ValidationResult {
    /// Create a new empty validation result.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an error.
    pub fn add_error(
        &mut self,
        field: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.errors
            .push(ValidationError { field: field.into(), message: message.into() });
    }

    /// Add error if condition is false.
    pub fn require(
        &mut self,
        condition: bool,
        field: impl Into<String>,
        message: impl Into<String>,
    ) {
        if !condition {
            self.add_error(field, message);
        }
    }

    /// Check if validation passed.
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    /// Get all errors.
    pub fn errors(&self) -> &[ValidationError] {
        &self.errors
    }

    /// Convert to CoreResult.
    pub fn into_result(self) -> CoreResult<()> {
        if self.is_valid() {
            Ok(())
        } else {
            let messages: Vec<String> = self
                .errors
                .iter()
                .map(|e| format!("{}: {}", e.field, e.message))
                .collect();
            Err(CoreError::validation(messages.join("; "), None::<String>))
        }
    }
}

/// Individual validation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

/// Trait for self-validating types.
pub trait Validate {
    /// Validate this instance.
    fn validate(&self) -> ValidationResult;
}

/// Validate a string is not empty.
pub fn validate_not_empty(
    value: &str,
    field: &str,
    result: &mut ValidationResult,
) {
    result.require(!value.trim().is_empty(), field, "must not be empty");
}

/// Validate string length.
pub fn validate_length(
    value: &str,
    field: &str,
    min: usize,
    max: usize,
    result: &mut ValidationResult,
) {
    let len = value.chars().count();
    if len < min {
        result.add_error(field, format!("must be at least {} characters", min));
    }
    if len > max {
        result.add_error(field, format!("must be at most {} characters", max));
    }
}

/// Validate numeric range.
pub fn validate_range<T: PartialOrd + fmt::Display>(
    value: T,
    field: &str,
    min: T,
    max: T,
    result: &mut ValidationResult,
) {
    if value < min {
        result.add_error(field, format!("must be >= {}", min));
    }
    if value > max {
        result.add_error(field, format!("must be <= {}", max));
    }
}

/// Validate positive number.
pub fn validate_positive<T: PartialOrd + fmt::Display + From<u8>>(
    value: T,
    field: &str,
    result: &mut ValidationResult,
) {
    if value <= T::from(0) {
        result.add_error(field, "must be positive");
    }
}

/// Validate non-zero number.
pub fn validate_nonzero<T: PartialEq + fmt::Display + From<u8>>(
    value: T,
    field: &str,
    result: &mut ValidationResult,
) {
    if value == T::from(0) {
        result.add_error(field, "must not be zero");
    }
}

/// Validate regex pattern.
pub fn validate_regex(
    pattern: &str,
    field: &str,
    result: &mut ValidationResult,
) {
    if let Err(e) = regex::Regex::new(pattern) {
        result.add_error(field, format!("invalid regex: {}", e));
    }
}

/// Validate UUID format.
pub fn validate_uuid(
    value: &str,
    field: &str,
    result: &mut ValidationResult,
) {
    if uuid::Uuid::parse_str(value).is_err() {
        result.add_error(field, "must be a valid UUID");
    }
}

/// Validate timestamp (RFC3339).
pub fn validate_timestamp(
    value: &str,
    field: &str,
    result: &mut ValidationResult,
) {
    if chrono::DateTime::parse_from_rfc3339(value).is_err() {
        result.add_error(field, "must be a valid RFC3339 timestamp");
    }
}

/// Validate file path exists.
pub fn validate_path_exists(
    path: &std::path::Path,
    field: &str,
    result: &mut ValidationResult,
) {
    if !path.exists() {
        result.add_error(field, "path does not exist");
    }
}

/// Validate directory exists.
pub fn validate_dir_exists(
    path: &std::path::Path,
    field: &str,
    result: &mut ValidationResult,
) {
    if !path.is_dir() {
        result.add_error(field, "must be an existing directory");
    }
}

/// Validate file is readable.
pub fn validate_readable(
    path: &std::path::Path,
    field: &str,
    result: &mut ValidationResult,
) {
    if std::fs::File::open(path).is_err() {
        result.add_error(field, "file is not readable");
    }
}

/// Validate file is writable (parent directory exists and is writable).
pub fn validate_writable(
    path: &std::path::Path,
    field: &str,
    result: &mut ValidationResult,
) {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            result.add_error(field, "parent directory does not exist");
        } else if std::fs::metadata(parent)
            .map(|m| m.permissions().readonly())
            .unwrap_or(true)
        {
            result.add_error(field, "parent directory is not writable");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_result() {
        let mut result = ValidationResult::new();
        assert!(result.is_valid());

        result.add_error("field1", "error1");
        assert!(!result.is_valid());
        assert_eq!(result.errors().len(), 1);

        result.require(false, "field2", "error2");
        assert_eq!(result.errors().len(), 2);

        let err = result.into_result();
        assert!(err.is_err());
    }

    #[test]
    fn test_validate_not_empty() {
        let mut result = ValidationResult::new();
        validate_not_empty("hello", "field", &mut result);
        assert!(result.is_valid());

        validate_not_empty("", "field", &mut result);
        assert!(!result.is_valid());

        validate_not_empty("   ", "field", &mut result);
        assert!(!result.is_valid());
    }

    #[test]
    fn test_validate_length() {
        let mut result = ValidationResult::new();
        validate_length("hello", "field", 3, 10, &mut result);
        assert!(result.is_valid());

        validate_length("hi", "field", 3, 10, &mut result);
        assert!(!result.is_valid());

        validate_length("hello world", "field", 3, 10, &mut result);
        assert!(!result.is_valid());
    }

    #[test]
    fn test_validate_range() {
        let mut result = ValidationResult::new();
        validate_range(5, "field", 1, 10, &mut result);
        assert!(result.is_valid());

        validate_range(0, "field", 1, 10, &mut result);
        assert!(!result.is_valid());

        validate_range(11, "field", 1, 10, &mut result);
        assert!(!result.is_valid());
    }

    #[test]
    fn test_validate_positive() {
        let mut result = ValidationResult::new();
        validate_positive(5, "field", &mut result);
        assert!(result.is_valid());

        validate_positive(0, "field", &mut result);
        assert!(!result.is_valid());

        validate_positive(-1, "field", &mut result);
        assert!(!result.is_valid());
    }

    #[test]
    fn test_validate_regex() {
        let mut result = ValidationResult::new();
        validate_regex(r"\d+", "field", &mut result);
        assert!(result.is_valid());

        validate_regex(r"[invalid", "field", &mut result);
        assert!(!result.is_valid());
    }

    #[test]
    fn test_validate_uuid() {
        let mut result = ValidationResult::new();
        validate_uuid("550e8400-e29b-41d4-a716-446655440000", "field", &mut result);
        assert!(result.is_valid());

        validate_uuid("not-a-uuid", "field", &mut result);
        assert!(!result.is_valid());
    }
}
