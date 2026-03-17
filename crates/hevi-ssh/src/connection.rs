use crate::error::SshError;
use std::time::{Duration, Instant};

/// SSH connection credentials
#[derive(Debug, Clone)]
pub struct SshCredentials {
    pub username: String,
    pub password: Option<String>,
    pub private_key: Option<String>,
}

impl SshCredentials {
    pub fn new(username: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: None,
            private_key: None,
        }
    }

    pub fn with_password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }
}

/// SSH connection handle
#[derive(Debug)]
pub struct SshConnection {
    ip_address: String,
    credentials: SshCredentials,
    connected_at: Instant,
    last_used: Instant,
}

impl SshConnection {
    pub fn new(ip_address: String, credentials: SshCredentials) -> Self {
        let now = Instant::now();
        Self {
            ip_address,
            credentials,
            connected_at: now,
            last_used: now,
        }
    }

    pub fn ip_address(&self) -> &str {
        &self.ip_address
    }

    pub fn update_last_used(&mut self) {
        self.last_used = Instant::now();
    }

    pub fn idle_duration(&self) -> Duration {
        self.last_used.elapsed()
    }

    pub fn is_idle_longer_than(&self, duration: Duration) -> bool {
        self.idle_duration() > duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_credentials() {
        let creds = SshCredentials::new("admin").with_password("secret");
        assert_eq!(creds.username, "admin");
        assert_eq!(creds.password, Some("secret".to_string()));
    }

    #[test]
    fn should_track_idle_time() {
        let mut conn = SshConnection::new("192.168.1.1".to_string(), SshCredentials::new("admin"));

        std::thread::sleep(Duration::from_millis(10));
        assert!(conn.idle_duration() >= Duration::from_millis(10));
        assert!(conn.is_idle_longer_than(Duration::from_millis(5)));
    }
}
