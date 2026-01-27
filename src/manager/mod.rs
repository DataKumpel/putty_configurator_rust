use crate::connections::Connection;

pub struct ConnectionManager {
    connections: Vec<Connection>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            connections: Vec::new(),
        }
    }

    pub fn add(&mut self, connection: Connection) {
        self.connections.push(connection);
    }

    pub fn remove(&mut self, id: &str) {
        self.connections.retain(|c| c.id != id);
    }

    pub fn get(&self, id: &str) -> Option<&Connection> {
        self.connections.iter().find(|c| c.id == id)
    }

    pub fn list(&self) -> &[Connection] {
        &self.connections
    }

    pub fn list_mut(&mut self) -> &mut [Connection] {
        &mut self.connections
    }

    pub fn update(&mut self, connection: Connection) -> Result<(), String> {
        if let Some(existing) = self.connections.iter_mut().find(|c| c.id == connection.id) {
            *existing = connection;
            Ok(())
        } else {
            Err("Connection not found".to_string())
        }
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}
