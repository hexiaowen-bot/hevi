use hevi_core::types::NodeId;

#[derive(Debug, Clone)]
pub struct VoteRequest {
    pub term: u64,
    pub candidate_id: NodeId,
    pub last_log_index: u64,
    pub last_log_term: u64,
}

#[derive(Debug, Clone)]
pub struct VoteResponse {
    pub term: u64,
    pub vote_granted: bool,
}

#[derive(Debug, Clone)]
pub struct AppendEntriesRequest {
    pub term: u64,
    pub leader_id: NodeId,
    pub prev_log_index: u64,
    pub prev_log_term: u64,
    pub entries: Vec<LogEntry>,
    pub leader_commit: u64,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub term: u64,
    pub index: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct AppendEntriesResponse {
    pub term: u64,
    pub success: bool,
    pub match_index: u64,
}

#[derive(Debug, Clone)]
pub struct SnapshotChunk {
    pub term: u64,
    pub data: Vec<u8>,
    pub offset: u64,
    pub done: bool,
}

#[derive(Debug, Clone)]
pub struct InstallSnapshotRequest {
    pub term: u64,
    pub leader_id: NodeId,
    pub last_included_index: u64,
    pub last_included_term: u64,
    pub chunks: Vec<SnapshotChunk>,
}

#[derive(Debug, Clone)]
pub struct InstallSnapshotResponse {
    pub term: u64,
    pub success: bool,
}

#[derive(Debug)]
pub struct ClusterGrpcService {
    node_id: NodeId,
    current_term: u64,
}

impl ClusterGrpcService {
    pub fn new(node_id: NodeId) -> Self {
        Self {
            node_id,
            current_term: 0,
        }
    }

    pub fn request_vote(&self, req: VoteRequest) -> VoteResponse {
        let vote_granted = req.term >= self.current_term;

        VoteResponse {
            term: self.current_term.max(req.term),
            vote_granted,
        }
    }

    pub fn append_entries(&self, req: AppendEntriesRequest) -> AppendEntriesResponse {
        let success = req.term >= self.current_term;

        AppendEntriesResponse {
            term: self.current_term.max(req.term),
            success,
            match_index: req.prev_log_index + req.entries.len() as u64,
        }
    }

    pub fn install_snapshot(&self, req: InstallSnapshotRequest) -> InstallSnapshotResponse {
        let success = req.term >= self.current_term;

        InstallSnapshotResponse {
            term: self.current_term.max(req.term),
            success,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_handle_vote_request() {
        let node_id = NodeId::new();
        let service = ClusterGrpcService::new(node_id);

        let req = VoteRequest {
            term: 1,
            candidate_id: NodeId::new(),
            last_log_index: 0,
            last_log_term: 0,
        };

        let resp = service.request_vote(req);
        assert!(resp.vote_granted);
    }

    #[test]
    fn should_handle_append_entries() {
        let node_id = NodeId::new();
        let service = ClusterGrpcService::new(node_id);

        let req = AppendEntriesRequest {
            term: 1,
            leader_id: NodeId::new(),
            prev_log_index: 0,
            prev_log_term: 0,
            entries: vec![],
            leader_commit: 0,
        };

        let resp = service.append_entries(req);
        assert!(resp.success);
    }

    #[test]
    fn should_handle_install_snapshot() {
        let node_id = NodeId::new();
        let service = ClusterGrpcService::new(node_id);

        let req = InstallSnapshotRequest {
            term: 1,
            leader_id: NodeId::new(),
            last_included_index: 10,
            last_included_term: 1,
            chunks: vec![],
        };

        let resp = service.install_snapshot(req);
        assert!(resp.success);
    }
}
