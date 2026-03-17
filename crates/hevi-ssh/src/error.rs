use thiserror::Error;

/// SSH connection errors
#[derive(Error, Debug, Clone, PartialEq)]
pub enum SshError {
    #[error("Connection failed: {0}")]
    Connection(String),

    #[error("Authentication failed: {0}")]
    Authentication(String),

    #[error("Command execution failed: {0}")]
    CommandExecution(String),

    #[error("Pool exhausted")]
    PoolExhausted,

    #[error("Timeout")]
    Timeout,

    #[error("Invalid credentials")]
    InvalidCredentials,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_connection_should_display_correctly() {
        let err = SshError::Connection("refused".to_string());
        assert_eq!(err.to_string(), "Connection failed: refused");
    }

    #[test]
    fn error_authentication_should_display_correctly() {
        let err = SshError::Authentication("invalid key".to_string());
        assert_eq!(err.to_string(), "Authentication failed: invalid key");
    }
}
