use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;

/// WebSocket server
#[derive(Debug)]
pub struct WebSocketServer {
    connections: Arc<RwLock<HashSet<String>>>,
}

impl WebSocketServer {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashSet::new())),
        }
    }

    pub async fn add_connection(&self, id: String) {
        let mut connections = self.connections.write().await;
        connections.insert(id);
    }

    pub async fn remove_connection(&self, id: &str) {
        let mut connections = self.connections.write().await;
        connections.remove(id);
    }

    pub async fn connection_count(&self) -> usize {
        let connections = self.connections.read().await;
        connections.len()
    }
}

impl Default for WebSocketServer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn should_track_connections() {
        let server = WebSocketServer::new();
        server.add_connection("conn-1".to_string()).await;
        assert_eq!(server.connection_count().await, 1);
        
        server.remove_connection("conn-1").await;
        assert_eq!(server.connection_count().await, 0);
    }
}
