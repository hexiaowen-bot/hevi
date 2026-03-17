use hevi_core::types::{DeviceId, TaskId};
use std::sync::Arc;
use tokio::sync::{Semaphore, RwLock};

/// Subtask for execution
#[derive(Debug, Clone)]
pub struct Subtask {
    pub id: String,
    pub task_id: TaskId,
    pub device_id: DeviceId,
    pub command: String,
    pub retry_count: u32,
}

impl Subtask {
    pub fn new(
        task_id: TaskId,
        device_id: DeviceId,
        command: impl Into<String>,
    ) -> Self {
        Self {
            id: format!("{}-{}", task_id, device_id),
            task_id,
            device_id,
            command: command.into(),
            retry_count: 0,
        }
    }
}

/// Subtask execution result
#[derive(Debug, Clone)]
pub struct SubtaskResult {
    pub subtask_id: String,
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}

/// Agent for executing subtasks
#[derive(Debug, Clone)]
pub struct Agent {
    pub id: String,
}

impl Agent {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    pub async fn execute(&self,
        subtask: &Subtask
    ) -> SubtaskResult {
        // Mock execution
        SubtaskResult {
            subtask_id: subtask.id.clone(),
            success: true,
            output: format!("Executed: {}", subtask.command),
            error: None,
        }
    }
}

/// Agent pool for managing concurrent execution
#[derive(Debug)]
pub struct AgentPool {
    size: usize,
    semaphore: Arc<Semaphore>,
}

impl AgentPool {
    pub fn new(size: usize) -> Self {
        Self {
            size,
            semaphore: Arc::new(Semaphore::new(size)),
        }
    }

    pub async fn execute_subtask(
        &self,
        agent: Agent,
        subtask: Subtask
    ) -> SubtaskResult {
        let _permit = self.semaphore.acquire().await;
        agent.execute(&subtask).await
    }

    pub fn size(&self) -> usize {
        self.size
    }
}

impl Default for AgentPool {
    fn default() -> Self {
        Self::new(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_create_agent_pool() {
        let pool = AgentPool::new(50);
        assert_eq!(pool.size(), 50);
    }

    #[tokio::test]
    async fn should_execute_subtask() {
        let pool = AgentPool::new(10);
        let agent = Agent::new("agent-1");
        let subtask = Subtask::new(
            TaskId::new(),
            DeviceId::new(),
            "echo test"
        );
        
        let result = pool.execute_subtask(agent, subtask.clone()).await;
        assert_eq!(result.subtask_id, subtask.id);
        assert!(result.success);
    }
}
