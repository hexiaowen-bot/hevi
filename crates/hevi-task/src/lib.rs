use serde::{Deserialize, Serialize};

pub mod definition;
pub mod scheduler;
pub mod agent;
pub mod progress;

pub use definition::{Task, TaskStatus, TaskPriority, TaskDefinition};
pub use scheduler::TaskScheduler;
pub use agent::{AgentPool, Agent, Subtask};
pub use progress::{ProgressTracker, TaskProgress};
