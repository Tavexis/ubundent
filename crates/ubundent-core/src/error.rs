//! Error types for UBUNDENT core.

use std::fmt;
use thiserror::Error;

/// Result type alias for core operations.
pub type CoreResult<T> = Result<T, CoreError>;

/// Core error types.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Invalid identifier format.
    #[error("invalid {kind} identifier: {value}")]
    InvalidId {
        /// The kind of identifier (e.g., "investigation", "event", "process").
        kind: &'static str,
        /// The invalid value.
        value: String,
    },

    /// Invalid timestamp.
    #[error("invalid timestamp: {reason}")]
    InvalidTimestamp {
        /// Reason for invalidity.
        reason: String,
    },

    /// Invalid process identity.
    #[error("invalid process identity: {reason}")]
    InvalidProcessIdentity {
        /// Reason for invalidity.
        reason: String,
    },

    /// Validation error with context.
    #[error("validation failed: {message}")]
    Validation {
        /// Validation error message.
        message: String,
        /// Optional field name that failed validation.
        field: Option<String>,
    },

    /// Configuration error.
    #[error("configuration error: {message}")]
    Configuration {
        /// Configuration error message.
        message: String,
    },

    /// Serialization/deserialization error.
    #[error("serialization error: {source}")]
    Serialization {
        /// Source error.
        #[from]
        source: serde_json::Error,
    },

    /// I/O error.
    #[error("I/O error: {source}")]
    Io {
        /// Source error.
        #[from]
        source: std::io::Error,
    },

    /// UUID parsing error.
    #[error("UUID error: {source}")]
    Uuid {
        /// Source error.
        #[from]
        source: uuid::Error,
    },

    /// Time parsing error.
    #[error("time parsing error: {source}")]
    TimeParse {
        /// Source error.
        #[from]
        source: chrono::ParseError,
    },

    /// Hex decoding error.
    #[error("hex decoding error: {source}")]
    HexDecode {
        /// Source error.
        #[from]
        source: hex::FromHexError,
    },

    /// SQLite error.
    #[error("database error: {source}")]
    Sqlite {
        /// Source error.
        #[from]
        source: rusqlite::Error,
    },

    /// Generic error with context.
    #[error("{message}")]
    Other {
        /// Error message.
        message: String,
    },
}

impl CoreError {
    /// Create an invalid ID error.
    pub fn invalid_id(
        kind: &'static str,
        value: impl Into<String>,
    ) -> Self {
        Self::InvalidId { kind, value: value.into() }
    }

    /// Create a validation error.
    pub fn validation(
        message: impl Into<String>,
        field: Option<impl Into<String>>,
    ) -> Self {
        Self::Validation { message: message.into(), field: field.map(Into::into) }
    }

    /// Create a configuration error.
    pub fn configuration(message: impl Into<String>) -> Self {
        Self::Configuration { message: message.into() }
    }

    /// Create a generic error.
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other { message: message.into() }
    }
}

/// Trait for converting to CoreError with context.
pub trait IntoCoreError<T> {
    /// Convert with additional context.
    fn with_context(
        self,
        context: impl fmt::Display,
    ) -> CoreResult<T>;
}

impl<T, E> IntoCoreError<T> for Result<T, E>
where
    E: fmt::Display + Send + Sync + 'static,
{
    fn with_context(
        self,
        context: impl fmt::Display,
    ) -> CoreResult<T> {
        self.map_err(|e| CoreError::other(format!("{}: {}", context, e)))
    }
}

/// Extension trait for adding context to anyhow errors.
pub trait CoreContext<T> {
    /// Add context to the error.
    fn context_core(
        self,
        context: impl fmt::Display,
    ) -> CoreResult<T>;
}

impl<T> CoreContext<T> for anyhow::Result<T> {
    fn context_core(
        self,
        context: impl fmt::Display,
    ) -> CoreResult<T> {
        self.map_err(|e| CoreError::other(format!("{}: {}", context, e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_id_error() {
        let err = CoreError::invalid_id("investigation", "not-a-uuid");
        assert!(err.to_string().contains("investigation"));
        assert!(err.to_string().contains("not-a-uuid"));
    }

    #[test]
    fn test_validation_error() {
        let err = CoreError::validation("field too long", Some("name"));
        assert!(err.to_string().contains("field too long"));
    }

    #[test]
    fn test_configuration_error() {
        let err = CoreError::configuration("missing required field");
        assert!(err.to_string().contains("missing required field"));
    }
}
