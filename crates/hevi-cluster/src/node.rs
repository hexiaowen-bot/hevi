use hevi_core::types::NodeId;

/// Raft node role
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeRole {
    Follower,
    Candidate,
    Leader,
}

impl Default for NodeRole {
    fn default() -> Self {
        NodeRole::Follower
    }
}

/// Cluster node
#[derive(Debug)]
pub struct ClusterNode {
    pub id: NodeId,
    pub role: NodeRole,
    pub current_term: u64,
}

impl ClusterNode {
    pub fn new(id: NodeId) -> Self {
        Self {
            id,
            role: NodeRole::Follower,
            current_term: 0,
        }
    }

    pub fn become_candidate(&mut self) {
        self.role = NodeRole::Candidate;
        self.current_term += 1;
    }

    pub fn become_leader(&mut self) {
        self.role = NodeRole::Leader;
    }

    pub fn become_follower(&mut self, term: u64) {
        self.role = NodeRole::Follower;
        self.current_term = term;
    }

    pub fn is_leader(&self) -> bool {
        self.role == NodeRole::Leader
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_start_as_follower() {
        let node = ClusterNode::new(NodeId::new());
        assert_eq!(node.role, NodeRole::Follower);
        assert_eq!(node.current_term, 0);
    }

    #[test]
    fn should_become_candidate() {
        let mut node = ClusterNode::new(NodeId::new());
        node.become_candidate();
        assert_eq!(node.role, NodeRole::Candidate);
        assert_eq!(node.current_term, 1);
    }

    #[test]
    fn should_become_leader() {
        let mut node = ClusterNode::new(NodeId::new());
        node.become_candidate();
        node.become_leader();
        assert_eq!(node.role, NodeRole::Leader);
        assert!(node.is_leader());
    }
}
