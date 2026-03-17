use chrono::{DateTime, Utc};
use hevi_core::types::{DeviceId, TaskId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Task execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl Default for TaskStatus {
    fn default() -> Self {
        TaskStatus::Pending
    }
}

/// Task priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

impl Default for TaskPriority {
    fn default() -> Self {
        TaskPriority::Medium
    }
}

/// Task operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub name: String,
    pub command: String,
}

/// Task definition for creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDefinition {
    pub name: String,
    pub description: Option<String>,
    pub priority: TaskPriority,
    pub target_devices: Vec<DeviceId>,
    pub operations: Vec<Operation>,
    pub dependencies: Vec<TaskId>,
}

impl TaskDefinition {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            priority: TaskPriority::Medium,
            target_devices: Vec::new(),
            operations: Vec::new(),
            dependencies: Vec::new(),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Task name cannot be empty".to_string());
        }
        if self.target_devices.is_empty() {
            return Err("Task must have at least one target device".to_string());
        }
        if self.operations.is_empty() {
            return Err("Task must have at least one operation".to_string());
        }
        // Check for circular dependencies would go here
        Ok(())
    }
}

/// Task entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub definition: TaskDefinition,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub progress: u8,
}

impl Task {
    pub fn new(definition: TaskDefinition) -> Result<Self, String> {
        definition.validate()?;
        Ok(Self {
            id: TaskId::new(),
            definition,
            status: TaskStatus::Pending,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            progress: 0,
        })
    }

    pub fn start(&mut self) {
        self.status = TaskStatus::Running;
        self.started_at = Some(Utc::now());
    }

    pub fn complete(&mut self) {
        self.status = TaskStatus::Completed;
        self.completed_at = Some(Utc::now());
        self.progress = 100;
    }

    pub fn fail(&mut self) {
        self.status = TaskStatus::Failed;
        self.completed_at = Some(Utc::now());
    }

    pub fn update_progress(&mut self, progress: u8) {
        self.progress = progress.min(100);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_task() {
        let def = TaskDefinition::new("Test Task")
            .target_devices(vec![DeviceId::new()])
            .operations(vec![Operation {
                name: "test".to_string(),
                command: "echo test".to_string(),
            }]);

        let task = Task::new(def).unwrap();
        assert_eq!(task.definition.name, "Test Task");
        assert_eq!(task.status, TaskStatus::Pending);
        assert_eq!(task.progress, 0);
    }

    #[test]
    fn should_fail_validation_without_devices() {
        let def = TaskDefinition::new("Test Task");
        let result = Task::new(def);
        assert!(result.is_err());
    }

    #[test]
    fn should_update_progress() {
        let def = TaskDefinition::new("Test Task")
            .target_devices(vec![DeviceId::new()])
            .operations(vec![Operation {
                name: "test".to_string(),
                command: "echo test".to_string(),
            }]);

        let mut task = Task::new(def).unwrap();
        task.update_progress(50);
        assert_eq!(task.progress, 50);

        // Should cap at 100
        task.update_progress(150);
        assert_eq!(task.progress, 100);
    }
}

impl TaskDefinition {
    pub fn target_devices(mut self, devices: Vec<DeviceId>) -> Self {
        self.target_devices = devices;
        self
    }

    pub fn operations(mut self, ops: Vec<Operation>) -> Self {
        self.operations = ops;
        self
    }

    pub fn priority(mut self, p: TaskPriority) -> Self {
        self.priority = p;
        self
    }
}
