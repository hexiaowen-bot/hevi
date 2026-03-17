use hevi_core::types::TaskId;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Task progress information
#[derive(Debug, Clone)]
pub struct TaskProgress {
    pub task_id: TaskId,
    pub total_subtasks: u32,
    pub completed_subtasks: u32,
    pub failed_subtasks: u32,
    pub percentage: u8,
}

impl TaskProgress {
    pub fn new(task_id: TaskId, total: u32) -> Self {
        Self {
            task_id,
            total_subtasks: total,
            completed_subtasks: 0,
            failed_subtasks: 0,
            percentage: 0,
        }
    }

    pub fn complete_subtask(&mut self,
        success: bool
    ) {
        if success {
            self.completed_subtasks += 1;
        } else {
            self.failed_subtasks += 1;
        }
        self.update_percentage();
    }

    fn update_percentage(&mut self
    ) {
        let total = self.completed_subtasks + self.failed_subtasks;
        if self.total_subtasks > 0 {
            self.percentage = ((total as f64 / self.total_subtasks as f64) * 100.0) as u8;
        }
    }
}

/// Progress tracker for all tasks
#[derive(Debug)]
pub struct ProgressTracker {
    progress: Arc<RwLock<HashMap<TaskId, TaskProgress>>>,
}

impl ProgressTracker {
    pub fn new() -> Self {
        Self {
            progress: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn init_task(&self,
        task_id: TaskId,
        total_subtasks: u32
    ) {
        let mut progress = self.progress.write().await;
        progress.insert(task_id, TaskProgress::new(task_id, total_subtasks));
    }

    pub async fn update_progress(&self,
        task_id: TaskId,
        success: bool
    ) -> Option<TaskProgress> {
        let mut progress = self.progress.write().await;
        if let Some(p) = progress.get_mut(&task_id) {
            p.complete_subtask(success);
            Some(p.clone())
        } else {
            None
        }
    }

    pub async fn get_progress(&self,
        task_id: TaskId
    ) -> Option<TaskProgress> {
        let progress = self.progress.read().await;
        progress.get(&task_id).cloned()
    }
}

impl Default for ProgressTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_track_progress() {
        let tracker = ProgressTracker::new();
        let task_id = TaskId::new();
        
        tracker.init_task(task_id, 10).await;
        
        // Complete 3 subtasks
        for _ in 0..3 {
            tracker.update_progress(task_id, true).await;
        }
        
        let progress = tracker.get_progress(task_id).await.unwrap();
        assert_eq!(progress.completed_subtasks, 3);
        assert_eq!(progress.percentage, 30);
    }

    #[tokio::test]
    async fn should_calculate_percentage() {
        let mut progress = TaskProgress::new(TaskId::new(), 5);
        
        progress.complete_subtask(true);
        assert_eq!(progress.percentage, 20);
        
        progress.complete_subtask(true);
        assert_eq!(progress.percentage, 40);
    }
}
