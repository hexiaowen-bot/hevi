use hevi_core::types::NodeId;
use std::collections::HashMap;
use std::net::SocketAddr;

/// Node status in cluster
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeStatus {
    Online,
    Offline,
    Suspect,
}

/// Node information
#[derive(Debug, Clone)]
pub struct NodeInfo {
    pub id: NodeId,
    pub address: SocketAddr,
    pub status: NodeStatus,
    pub last_heartbeat: std::time::Instant,
}

/// Cluster membership management
#[derive(Debug)]
pub struct ClusterMembership {
    nodes: HashMap<NodeId, NodeInfo>,
    this_node: NodeId,
}

impl ClusterMembership {
    pub fn new(this_node: NodeId) -> Self {
        Self {
            nodes: HashMap::new(),
            this_node,
        }
    }

    pub fn add_node(&mut self, info: NodeInfo) {
        self.nodes.insert(info.id, info);
    }

    pub fn remove_node(&mut self, node_id: NodeId) -> Option<NodeInfo> {
        self.nodes.remove(&node_id)
    }

    pub fn get_node(&self, node_id: NodeId) -> Option<&NodeInfo> {
        self.nodes.get(&node_id)
    }

    pub fn update_heartbeat(&mut self, node_id: NodeId) {
        if let Some(node) = self.nodes.get_mut(&node_id) {
            node.last_heartbeat = std::time::Instant::now();
            node.status = NodeStatus::Online;
        }
    }

    pub fn mark_offline(&mut self, node_id: NodeId) {
        if let Some(node) = self.nodes.get_mut(&node_id) {
            node.status = NodeStatus::Offline;
        }
    }

    pub fn get_online_nodes(&self) -> Vec<&NodeInfo> {
        self.nodes
            .values()
            .filter(|n| n.status == NodeStatus::Online)
            .collect()
    }

    pub fn member_count(&self) -> usize {
        self.nodes.len() + 1 // +1 for this node
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_add_node() {
        let mut membership = ClusterMembership::new(NodeId::new());
        let node = NodeInfo {
            id: NodeId::new(),
            address: "127.0.0.1:8080".parse().unwrap(),
            status: NodeStatus::Online,
            last_heartbeat: std::time::Instant::now(),
        };

        membership.add_node(node);
        assert_eq!(membership.member_count(), 2);
    }

    #[test]
    fn should_get_online_nodes() {
        let mut membership = ClusterMembership::new(NodeId::new());

        let online_node = NodeInfo {
            id: NodeId::new(),
            address: "127.0.0.1:8080".parse().unwrap(),
            status: NodeStatus::Online,
            last_heartbeat: std::time::Instant::now(),
        };

        let offline_node = NodeInfo {
            id: NodeId::new(),
            address: "127.0.0.1:8081".parse().unwrap(),
            status: NodeStatus::Offline,
            last_heartbeat: std::time::Instant::now(),
        };

        membership.add_node(online_node);
        membership.add_node(offline_node);

        let online = membership.get_online_nodes();
        assert_eq!(online.len(), 1);
    }
}
