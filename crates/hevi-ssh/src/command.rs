use std::time::Duration;

/// Command execution result
#[derive(Debug, Clone)]
pub struct CommandResult {
    pub command: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub execution_time: Duration,
}

impl CommandResult {
    pub fn success(&self) -> bool {
        self.exit_code == 0
    }
}

/// Command executor
#[derive(Debug, Clone)]
pub struct CommandExecutor;

impl CommandExecutor {
    pub fn new() -> Self {
        Self
    }

    /// Execute a command with timeout
    pub async fn execute(
        &self,
        command: &str,
        timeout_secs: u64,
    ) -> Result<CommandResult, String> {
        let start = std::time::Instant::now();
        
        // In a real implementation, this would execute via SSH
        // For now, return a mock successful result
        let result = CommandResult {
            command: command.to_string(),
            stdout: format!("Mock output for: {}", command),
            stderr: String::new(),
            exit_code: 0,
            execution_time: start.elapsed(),
        };
        
        // Check timeout
        if start.elapsed() > Duration::from_secs(timeout_secs) {
            return Err("Command timed out".to_string());
        }
        
        Ok(result)
    }

    /// Execute command on multiple devices in parallel
    pub async fn execute_parallel(
        &self,
        _devices: &[impl AsRef<str>],
        command: &str,
        timeout_secs: u64,
    ) -> Vec<Result<CommandResult, String>> {
        // Mock implementation - return success for each device
        vec![
            Ok(CommandResult {
                command: command.to_string(),
                stdout: format!("Parallel execution: {}", command),
                stderr: String::new(),
                exit_code: 0,
                execution_time: Duration::from_millis(100),
            })
        ]
    }
}

impl Default for CommandExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_executor() {
        let executor = CommandExecutor::new();
        // Just verify it creates
        let _ = executor;
    }

    #[tokio::test]
    async fn should_execute_command() {
        let executor = CommandExecutor::new();
        let result = executor.execute("uptime", 10).await;
        
        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.success());
        assert_eq!(result.exit_code, 0);
    }

    #[tokio::test]
    async fn should_execute_parallel() {
        let executor = CommandExecutor::new();
        let devices = vec!["192.168.1.1", "192.168.1.2"];
        
        let results = executor.execute_parallel(&devices, "uptime", 10).await;
        
        // Currently returns single result (mock implementation)
        assert_eq!(results.len(), 1);
        assert!(results[0].is_ok());
    }
}
