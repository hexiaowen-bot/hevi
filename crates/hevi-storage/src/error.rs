use thiserror::Error;

/// Storage layer errors
#[derive(Error, Debug, Clone, PartialEq)]
pub enum StorageError {
    #[error("Database connection error: {0}")]
    Connection(String),

    #[error("Query execution failed: {0}")]
    Query(String),

    #[error("Migration error: {0}")]
    Migration(String),

    #[error("Entity not found: {0}")]
    NotFound(String),

    #[error("Constraint violation: {0}")]
    Constraint(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Pool exhausted")]
    PoolExhausted,

    #[error("Timeout waiting for connection")]
    Timeout,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_connection_should_display_correctly() {
        let err = StorageError::Connection("pool maxed out".to_string());
        assert_eq!(err.to_string(), "Database connection error: pool maxed out");
    }

    #[test]
    fn error_query_should_display_correctly() {
        let err = StorageError::Query("syntax error".to_string());
        assert_eq!(err.to_string(), "Query execution failed: syntax error");
    }

    #[test]
    fn error_not_found_should_display_correctly() {
        let err = StorageError::NotFound("device-123".to_string());
        assert_eq!(err.to_string(), "Entity not found: device-123");
    }

    #[test]
    fn error_constraint_should_display_correctly() {
        let err = StorageError::Constraint("unique constraint".to_string());
        assert_eq!(err.to_string(), "Constraint violation: unique constraint");
    }

    #[test]
    fn error_should_implement_clone() {
        let err = StorageError::NotFound("test".to_string());
        let cloned = err.clone();
        assert_eq!(err, cloned);
    }
}
