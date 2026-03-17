use crate::types::{DeviceId, TaskId};
use async_trait::async_trait;
use std::any::TypeId;
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Trait that all events must implement
pub trait Event: Send + Sync + Debug + 'static {
    /// Get the event type name
    fn event_type(&self) -> &'static str;
}

/// Device connected event
#[derive(Debug, Clone)]
pub struct DeviceConnected {
    pub device_id: DeviceId,
    pub ip_address: String,
}

impl Event for DeviceConnected {
    fn event_type(&self) -> &'static str {
        "DeviceConnected"
    }
}

/// Device disconnected event
#[derive(Debug, Clone)]
pub struct DeviceDisconnected {
    pub device_id: DeviceId,
    pub reason: String,
}

impl Event for DeviceDisconnected {
    fn event_type(&self) -> &'static str {
        "DeviceDisconnected"
    }
}

/// Task created event
#[derive(Debug, Clone)]
pub struct TaskCreated {
    pub task_id: TaskId,
    pub name: String,
}

impl Event for TaskCreated {
    fn event_type(&self) -> &'static str {
        "TaskCreated"
    }
}

/// Task completed event
#[derive(Debug, Clone)]
pub struct TaskCompleted {
    pub task_id: TaskId,
    pub success: bool,
}

impl Event for TaskCompleted {
    fn event_type(&self) -> &'static str {
        "TaskCompleted"
    }
}

/// Task failed event
#[derive(Debug, Clone)]
pub struct TaskFailed {
    pub task_id: TaskId,
    pub error: String,
}

impl Event for TaskFailed {
    fn event_type(&self) -> &'static str {
        "TaskFailed"
    }
}

/// Subscription ID for unsubscribing
type SubscriptionId = u64;

/// Event handler trait
#[async_trait]
pub trait EventHandler: Send + Sync {
    /// Handle an event
    async fn handle(&self, event: Arc<dyn Event>);
}

/// Type-erased event handler
struct HandlerEntry {
    id: SubscriptionId,
    handler: Arc<dyn EventHandler>,
}

impl Debug for HandlerEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HandlerEntry")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Event bus for publish-subscribe pattern
#[derive(Debug)]
pub struct EventBus {
    handlers: Arc<RwLock<HashMap<TypeId, Vec<HandlerEntry>>>>,
    next_id: Arc<RwLock<SubscriptionId>>,
}

impl EventBus {
    /// Create a new event bus
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(RwLock::new(0)),
        }
    }

    /// Subscribe to a specific event type
    ///
    /// Returns a subscription ID that can be used to unsubscribe
    pub async fn subscribe<E: Event>(
        &self,
        handler: Arc<dyn EventHandler>,
    ) -> SubscriptionId {
        let id = {
            let mut next_id = self.next_id.write().await;
            let id = *next_id;
            *next_id += 1;
            id
        };

        let mut handlers = self.handlers.write().await;
        let entry = HandlerEntry { id, handler };

        handlers
            .entry(TypeId::of::<E>())
            .or_default()
            .push(entry);

        id
    }

    /// Unsubscribe from events
    pub async fn unsubscribe(
        &self,
        subscription_id: SubscriptionId,
    ) {
        let mut handlers = self.handlers.write().await;
        for handlers_list in handlers.values_mut() {
            handlers_list.retain(|entry| entry.id != subscription_id);
        }
    }

    /// Publish an event to all subscribers
    pub async fn publish<E: Event>(&self, event: E) {
        let event = Arc::new(event) as Arc<dyn Event>;
        let handlers = self.handlers.read().await;

        if let Some(handler_entries) = handlers.get(&TypeId::of::<E>()) {
            for entry in handler_entries {
                entry.handler.handle(Arc::clone(&event)).await;
            }
        }
    }

    /// Get the number of subscribers for an event type
    pub async fn subscriber_count<E: Event>(&self) -> usize {
        let handlers = self.handlers.read().await;
        handlers
            .get(&TypeId::of::<E>())
            .map(|list| list.len())
            .unwrap_or(0)
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TestHandler {
        counter: Arc<AtomicUsize>,
    }

    #[async_trait]
    impl EventHandler for TestHandler {
        async fn handle(&self, _event: Arc<dyn Event>) {
            self.counter.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[tokio::test]
    async fn should_deliver_event_to_single_subscriber() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicUsize::new(0));
        let handler: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: counter.clone(),
        });

        let _sub_id = bus.subscribe::<DeviceConnected>(handler).await;

        let event = DeviceConnected {
            device_id: DeviceId::new(),
            ip_address: "192.168.1.1".to_string(),
        };

        bus.publish(event).await;

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn should_deliver_event_to_multiple_subscribers() {
        let bus = EventBus::new();
        let counter1 = Arc::new(AtomicUsize::new(0));
        let counter2 = Arc::new(AtomicUsize::new(0));

        let handler1: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: counter1.clone(),
        });
        let handler2: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: counter2.clone(),
        });

        bus.subscribe::<DeviceConnected>(handler1).await;
        bus.subscribe::<DeviceConnected>(handler2).await;

        let event = DeviceConnected {
            device_id: DeviceId::new(),
            ip_address: "192.168.1.1".to_string(),
        };

        bus.publish(event).await;

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        assert_eq!(counter1.load(Ordering::SeqCst), 1);
        assert_eq!(counter2.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn should_not_deliver_after_unsubscribe() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicUsize::new(0));
        let handler: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: counter.clone(),
        });

        let sub_id = bus.subscribe::<DeviceConnected>(handler).await;

        let event = DeviceConnected {
            device_id: DeviceId::new(),
            ip_address: "192.168.1.1".to_string(),
        };

        bus.publish(event.clone()).await;
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 1);

        bus.unsubscribe(sub_id).await;

        bus.publish(event).await;
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn should_handle_different_event_types_independently() {
        let bus = EventBus::new();
        let device_counter = Arc::new(AtomicUsize::new(0));
        let task_counter = Arc::new(AtomicUsize::new(0));

        let device_handler: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: device_counter.clone(),
        });
        let task_handler: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: task_counter.clone(),
        });

        bus.subscribe::<DeviceConnected>(device_handler).await;
        bus.subscribe::<TaskCompleted>(task_handler).await;

        let device_event = DeviceConnected {
            device_id: DeviceId::new(),
            ip_address: "192.168.1.1".to_string(),
        };

        let task_event = TaskCompleted {
            task_id: TaskId::new(),
            success: true,
        };

        bus.publish(device_event).await;
        bus.publish(task_event).await;

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        assert_eq!(device_counter.load(Ordering::SeqCst), 1);
        assert_eq!(task_counter.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn should_track_subscriber_count() {
        let bus = EventBus::new();
        let handler: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: Arc::new(AtomicUsize::new(0)),
        });

        assert_eq!(bus.subscriber_count::<DeviceConnected>().await, 0);

        let sub_id = bus.subscribe::<DeviceConnected>(handler).await;
        assert_eq!(bus.subscriber_count::<DeviceConnected>().await, 1);

        bus.unsubscribe(sub_id).await;
        assert_eq!(bus.subscriber_count::<DeviceConnected>().await, 0);
    }

    #[test]
    fn event_types_should_return_correct_names() {
        let device_connected = DeviceConnected {
            device_id: DeviceId::new(),
            ip_address: "192.168.1.1".to_string(),
        };
        assert_eq!(device_connected.event_type(), "DeviceConnected");

        let device_disconnected = DeviceDisconnected {
            device_id: DeviceId::new(),
            reason: "timeout".to_string(),
        };
        assert_eq!(device_disconnected.event_type(), "DeviceDisconnected");

        let task_created = TaskCreated {
            task_id: TaskId::new(),
            name: "test".to_string(),
        };
        assert_eq!(task_created.event_type(), "TaskCreated");

        let task_completed = TaskCompleted {
            task_id: TaskId::new(),
            success: true,
        };
        assert_eq!(task_completed.event_type(), "TaskCompleted");

        let task_failed = TaskFailed {
            task_id: TaskId::new(),
            error: "error".to_string(),
        };
        assert_eq!(task_failed.event_type(), "TaskFailed");
    }

    #[test]
    fn handler_entry_should_have_debug_impl() {
        use std::any::TypeId;
        let entry = HandlerEntry {
            id: 123,
            handler: Arc::new(TestHandler {
                counter: Arc::new(AtomicUsize::new(0)),
            }),
        };
        let debug_str = format!("{:?}", entry);
        assert!(debug_str.contains("HandlerEntry"));
        assert!(debug_str.contains("123"));
    }

    #[tokio::test]
    async fn should_support_all_event_types() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicUsize::new(0));
        let handler: Arc<dyn EventHandler> = Arc::new(TestHandler {
            counter: counter.clone(),
        });

        bus.subscribe::<DeviceConnected>(handler.clone()).await;
        bus.subscribe::<DeviceDisconnected>(handler.clone()).await;
        bus.subscribe::<TaskCreated>(handler.clone()).await;
        bus.subscribe::<TaskCompleted>(handler.clone()).await;
        bus.subscribe::<TaskFailed>(handler).await;

        bus.publish(DeviceConnected {
            device_id: DeviceId::new(),
            ip_address: "192.168.1.1".to_string(),
        })
        .await;
        bus.publish(DeviceDisconnected {
            device_id: DeviceId::new(),
            reason: "timeout".to_string(),
        })
        .await;
        bus.publish(TaskCreated {
            task_id: TaskId::new(),
            name: "test".to_string(),
        })
        .await;
        bus.publish(TaskCompleted {
            task_id: TaskId::new(),
            success: true,
        })
        .await;
        bus.publish(TaskFailed {
            task_id: TaskId::new(),
            error: "failed".to_string(),
        })
        .await;

        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 5);
    }
}
