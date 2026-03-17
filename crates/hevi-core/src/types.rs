//! Core ID types and identifiers

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// A macro to generate strongly-typed ID wrappers around UUID
macro_rules! define_id {
    ($name:ident, $doc:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[doc = $doc]
        pub struct $name(Uuid);

        impl $name {
            /// Create a new ID with a random UUID v4
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            /// Create an ID from an existing UUID
            pub const fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            /// Get the underlying UUID
            pub const fn as_uuid(&self) -> Uuid {
                self.0
            }

            /// Parse an ID from a string
            pub fn parse_str(s: &str) -> Result<Self, uuid::Error> {
                Uuid::parse_str(s).map(Self)
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<Uuid> for $name {
            fn from(uuid: Uuid) -> Self {
                Self(uuid)
            }
        }

        impl From<$name> for Uuid {
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Uuid::parse_str(s).map(Self)
            }
        }
    };
}

define_id!(DeviceId, "Unique identifier for a device");
define_id!(TaskId, "Unique identifier for a task");
define_id!(NodeId, "Unique identifier for a cluster node");
define_id!(AgentId, "Unique identifier for an agent");
define_id!(SubtaskId, "Unique identifier for a subtask");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_id_should_be_unique() {
        let id1 = DeviceId::new();
        let id2 = DeviceId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn device_id_should_display_as_uuid() {
        let id = DeviceId::new();
        let uuid = id.as_uuid();
        assert_eq!(id.to_string(), uuid.to_string());
    }

    #[test]
    fn device_id_should_serialize_to_string() {
        let id = DeviceId::new();
        let json = serde_json::to_string(&id).unwrap();
        let parsed: DeviceId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn device_id_should_parse_from_string() {
        let uuid = Uuid::new_v4();
        let id = DeviceId::from_uuid(uuid);
        let id_str = id.to_string();
        let parsed = DeviceId::parse_str(&id_str).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn task_id_should_work() {
        let id = TaskId::new();
        let uuid = id.as_uuid();
        assert_eq!(id.to_string(), uuid.to_string());
    }

    #[test]
    fn node_id_should_work() {
        let id = NodeId::new();
        let uuid = id.as_uuid();
        assert_eq!(id.to_string(), uuid.to_string());
    }

    #[test]
    fn agent_id_should_work() {
        let id = AgentId::new();
        let uuid = id.as_uuid();
        assert_eq!(id.to_string(), uuid.to_string());
    }

    #[test]
    fn subtask_id_should_work() {
        let id = SubtaskId::new();
        let uuid = id.as_uuid();
        assert_eq!(id.to_string(), uuid.to_string());
    }

    #[test]
    fn id_should_convert_from_uuid() {
        let uuid = Uuid::new_v4();
        let id: DeviceId = uuid.into();
        assert_eq!(id.as_uuid(), uuid);
    }

    #[test]
    fn id_should_convert_to_uuid() {
        let id = DeviceId::new();
        let uuid: Uuid = id.into();
        assert_eq!(uuid, id.as_uuid());
    }

    #[test]
    fn id_should_have_default() {
        let id1: DeviceId = Default::default();
        let id2: DeviceId = Default::default();
        assert_ne!(id1, id2);
    }

    #[test]
    fn id_should_implement_clone_copy() {
        let id = DeviceId::new();
        let cloned = id.clone();
        let copied = id;
        assert_eq!(id, cloned);
        assert_eq!(id, copied);
    }

    #[test]
    fn id_should_be_hashable() {
        use std::collections::HashMap;
        let mut map: HashMap<DeviceId, String> = HashMap::new();
        let id = DeviceId::new();
        map.insert(id, "device".to_string());
        assert_eq!(map.get(&id), Some(&"device".to_string()));
    }
}
