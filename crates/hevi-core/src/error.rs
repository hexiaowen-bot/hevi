use thiserror::Error;

/// The main error type for hevi operations
#[derive(Error, Debug, Clone, PartialEq)]
pub enum HeviError {
    /// Input validation failed
    #[error("validation failed: {field} - {message}")]
    Validation { field: String, message: String },

    /// Requested resource was not found
    #[error("resource not found: {resource_type} with id {id}")]
    NotFound { resource_type: String, id: String },

    /// Connection to external system failed
    #[error("connection failed: {service} - {message}")]
    Connection { service: String, message: String },

    /// Authentication or authorization failed
    #[error("authentication failed: {message}")]
    Authentication { message: String },

    /// Operation timed out
    #[error("operation timed out after {duration_secs}s: {operation}")]
    Timeout {
        duration_secs: u64,
        operation: String,
    },

    /// Internal error (bug or unexpected condition)
    #[error("internal error: {message}")]
    Internal { message: String },

    /// I/O operation failed
    #[error("io error: {message}")]
    Io { message: String },

    /// Storage operation failed
    #[error("storage error: {message}")]
    Storage { message: String },

    /// Invalid configuration
    #[error("configuration error: {key} - {message}")]
    Config { key: String, message: String },
}

impl HeviError {
    /// Create a validation error
    pub fn validation(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Validation {
            field: field.into(),
            message: message.into(),
        }
    }

    /// Create a not found error
    pub fn not_found(resource_type: impl Into<String>, id: impl Into<String>) -> Self {
        Self::NotFound {
            resource_type: resource_type.into(),
            id: id.into(),
        }
    }

    /// Create a connection error
    pub fn connection(service: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Connection {
            service: service.into(),
            message: message.into(),
        }
    }

    /// Create an authentication error
    pub fn authentication(message: impl Into<String>) -> Self {
        Self::Authentication {
            message: message.into(),
        }
    }

    /// Create a timeout error
    pub fn timeout(duration_secs: u64, operation: impl Into<String>) -> Self {
        Self::Timeout {
            duration_secs,
            operation: operation.into(),
        }
    }

    /// Create an internal error
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }

    /// Create an I/O error
    pub fn io(message: impl Into<String>) -> Self {
        Self::Io {
            message: message.into(),
        }
    }

    /// Create a storage error
    pub fn storage(message: impl Into<String>) -> Self {
        Self::Storage {
            message: message.into(),
        }
    }

    /// Create a config error
    pub fn config(key: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Config {
            key: key.into(),
            message: message.into(),
        }
    }

    /// Check if this is a not found error
    pub fn is_not_found(&self) -> bool {
        matches!(self, Self::NotFound { .. })
    }

    /// Check if this is a validation error
    pub fn is_validation(&self) -> bool {
        matches!(self, Self::Validation { .. })
    }

    /// Check if this is a connection error
    pub fn is_connection(&self) -> bool {
        matches!(self, Self::Connection { .. })
    }

    /// Check if this is a timeout error
    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::Timeout { .. })
    }

    /// Check if this is an I/O error
    pub fn is_io(&self) -> bool {
        matches!(self, Self::Io { .. })
    }
}

impl From<std::io::Error> for HeviError {
    fn from(err: std::io::Error) -> Self {
        Self::Io {
            message: err.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_error_should_display_correctly() {
        let err = HeviError::validation("device_id", "cannot be empty");
        assert_eq!(
            err.to_string(),
            "validation failed: device_id - cannot be empty"
        );
    }

    #[test]
    fn not_found_error_should_display_correctly() {
        let err = HeviError::not_found("Device", "dev-123");
        assert_eq!(
            err.to_string(),
            "resource not found: Device with id dev-123"
        );
    }

    #[test]
    fn connection_error_should_display_correctly() {
        let err = HeviError::connection("database", "connection refused");
        assert_eq!(
            err.to_string(),
            "connection failed: database - connection refused"
        );
    }

    #[test]
    fn authentication_error_should_display_correctly() {
        let err = HeviError::authentication("invalid credentials");
        assert_eq!(
            err.to_string(),
            "authentication failed: invalid credentials"
        );
    }

    #[test]
    fn timeout_error_should_display_correctly() {
        let err = HeviError::timeout(30, "device discovery");
        assert_eq!(
            err.to_string(),
            "operation timed out after 30s: device discovery"
        );
    }

    #[test]
    fn internal_error_should_display_correctly() {
        let err = HeviError::internal("unexpected state");
        assert_eq!(err.to_string(), "internal error: unexpected state");
    }

    #[test]
    fn io_error_should_display_correctly() {
        let err = HeviError::io("file not found");
        assert_eq!(err.to_string(), "io error: file not found");
    }

    #[test]
    fn storage_error_should_display_correctly() {
        let err = HeviError::storage("table not found");
        assert_eq!(err.to_string(), "storage error: table not found");
    }

    #[test]
    fn config_error_should_display_correctly() {
        let err = HeviError::config("database_url", "invalid format");
        assert_eq!(
            err.to_string(),
            "configuration error: database_url - invalid format"
        );
    }

    #[test]
    fn should_convert_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "test error");
        let hevi_err: HeviError = io_err.into();
        assert!(hevi_err.is_io());
        assert_eq!(hevi_err.to_string(), "io error: test error");
    }

    #[test]
    fn should_check_error_types() {
        let not_found = HeviError::not_found("Device", "123");
        assert!(not_found.is_not_found());
        assert!(!not_found.is_validation());

        let validation = HeviError::validation("field", "error");
        assert!(validation.is_validation());
        assert!(!validation.is_not_found());

        let timeout = HeviError::timeout(10, "op");
        assert!(timeout.is_timeout());
        assert!(!timeout.is_not_found());

        let connection = HeviError::connection("db", "error");
        assert!(connection.is_connection());
        assert!(!connection.is_not_found());

        let io = HeviError::io("error");
        assert!(io.is_io());
        assert!(!io.is_not_found());
    }

    #[test]
    fn should_be_cloneable() {
        let err = HeviError::not_found("Device", "123");
        let cloned = err.clone();
        assert_eq!(err, cloned);
    }

    #[test]
    fn connection_error_should_be_detected() {
        let err = HeviError::connection("database", "failed");
        assert!(err.is_connection());
        assert!(!err.is_io());
        assert!(!err.is_timeout());
        assert!(!err.is_validation());
        assert!(!err.is_not_found());
    }

    #[test]
    fn timeout_error_should_be_detected() {
        let err = HeviError::timeout(30, "operation");
        assert!(err.is_timeout());
        assert!(!err.is_io());
        assert!(!err.is_connection());
        assert!(!err.is_validation());
        assert!(!err.is_not_found());
    }

    #[test]
    fn io_error_should_be_detected() {
        let err = HeviError::io("error");
        assert!(err.is_io());
        assert!(!err.is_timeout());
        assert!(!err.is_connection());
        assert!(!err.is_validation());
        assert!(!err.is_not_found());
    }
}
