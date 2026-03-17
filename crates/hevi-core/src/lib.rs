//! Core types, errors, and shared components for hevi
//!
//! This crate provides the foundational types and utilities used across
//! all hevi modules including device management, task scheduling,
//! and cluster coordination.

pub mod error;
pub mod events;
pub mod types;

pub use error::HeviError;
pub use events::{Event, EventBus};
pub use types::{AgentId, DeviceId, NodeId, SubtaskId, TaskId};
