use crate::definition::{Task, TaskStatus, TaskPriority};
use hevi_core::types::TaskId;
use std::collections::{BinaryHeap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Scheduled task wrapper for priority queue
#[derive(Debug, Clone)]
struct ScheduledTask {
    priority: TaskPriority,
    created_at: std::time::Instant,
    task: Task,
}

impl PartialEq for ScheduledTask {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.created_at == other.created_at
    }
}

impl Eq for ScheduledTask {}

impl PartialOrd for ScheduledTask {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ScheduledTask {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority)
            .then_with(|| other.created_at.cmp(&self.created_at))
    }
}

/// Task scheduler with priority queue
#[derive(Debug)]
pub struct TaskScheduler {
    queue: Arc<RwLock<BinaryHeap<ScheduledTask>>>,
    running: Arc<RwLock<HashMap<TaskId, Task>>>,
    completed: Arc<RwLock<HashMap<TaskId, Task>>>,
}

impl TaskScheduler {
    pub fn new() -> Self {
        Self {
            queue: Arc::new(RwLock::new(BinaryHeap::new())),
            running: Arc::new(RwLock::new(HashMap::new())),
            completed: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn submit_task(&self,
        task: Task
    ) -> Result<(), String> {
        let scheduled = ScheduledTask {
            priority: task.definition.priority,
            created_at: std::time::Instant::now(),
            task,
        };
        
        let mut queue = self.queue.write().await;
        queue.push(scheduled);
        Ok(())
    }

    pub async fn get_next_task(&self
    ) -> Option<Task> {
        let mut queue = self.queue.write().await;
        queue.pop().map(|s| s.task)
    }

    pub async fn start_task(&self,
        mut task: Task
    ) {
        task.start();
        let mut running = self.running.write().await;
        running.insert(task.id, task);
    }

    pub async fn complete_task(&self,
        task_id: TaskId
    ) -> Option<Task> {
        let mut running = self.running.write().await;
        if let Some(mut task) = running.remove(&task_id) {
            task.complete();
            let mut completed = self.completed.write().await;
            completed.insert(task_id, task.clone());
            Some(task)
        } else {
            None
        }
    }

    pub async fn fail_task(&self,
        task_id: TaskId
    ) -> Option<Task> {
        let mut running = self.running.write().await;
        if let Some(mut task) = running.remove(&task_id) {
            task.fail();
            let mut completed = self.completed.write().await;
            completed.insert(task_id, task.clone());
            Some(task)
        } else {
            None
        }
    }

    pub async fn queue_size(&self) -> usize {
        let queue = self.queue.read().await;
        queue.len()
    }

    pub async fn running_count(&self) -> usize {
        let running = self.running.read().await;
        running.len()
    }

    pub async fn get_running_task(&self,
        task_id: TaskId
    ) -> Option<Task> {
        let running = self.running.read().await;
        running.get(&task_id).cloned()
    }
}

impl Default for TaskScheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::{TaskDefinition, Operation};
    use hevi_core::types::DeviceId;

    #[tokio::test]
    async fn should_schedule_task() {
        let scheduler = TaskScheduler::new();
        let def = TaskDefinition::new("Test")
            .target_devices(vec![DeviceId::new()])
            .operations(vec![Operation { name: "test".to_string(), command: "echo".to_string() }]);
        let task = Task::new(def).unwrap();
        
        scheduler.submit_task(task).await.unwrap();
        assert_eq!(scheduler.queue_size().await, 1);
    }

    #[tokio::test]
    async fn should_get_highest_priority_first() {
        let scheduler = TaskScheduler::new();
        
        // Create tasks with different priorities
        let def_low = TaskDefinition::new("Low")
            .priority(TaskPriority::Low)
            .target_devices(vec![DeviceId::new()])
            .operations(vec![Operation { name: "test".to_string(), command: "echo".to_string() }]);
        
        let def_high = TaskDefinition::new("High")
            .priority(TaskPriority::High)
            .target_devices(vec![DeviceId::new()])
            .operations(vec![Operation { name: "test".to_string(), command: "echo".to_string() }]);
        
        let task_low = Task::new(def_low).unwrap();
        let task_high = Task::new(def_high).unwrap();
        
        scheduler.submit_task(task_low).await.unwrap();
        scheduler.submit_task(task_high).await.unwrap();
        
        let next = scheduler.get_next_task().await.unwrap();
        assert_eq!(next.definition.name, "High");
    }
}
