use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::connections::Connection;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    pub connections: Vec<Connection>,
}

impl ConnectionConfig {
    pub fn new() -> Self {
        Self {
            connections: Vec::new(),
        }
    }

    pub fn add_connection(&mut self, connection: Connection) {
        self.connections.push(connection);
    }

    pub fn remove_connection(&mut self, id: &str) {
        self.connections.retain(|c| c.id != id);
    }

    pub fn get_connection(&self, id: &str) -> Option<&Connection> {
        self.connections.iter().find(|c| c.id == id)
    }

    pub fn get_connection_mut(&mut self, id: &str) -> Option<&mut Connection> {
        self.connections.iter_mut().find(|c| c.id == id)
    }

    pub fn list_connections(&self) -> &[Connection] {
        &self.connections
    }

    pub fn save(&self, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn load(path: &PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        if !path.exists() {
            return Ok(Self::new());
        }

        let json = fs::read_to_string(path)?;
        let config: Self = serde_json::from_str(&json)?;
        Ok(config)
    }
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self::new()
    }
}

pub fn get_config_path() -> PathBuf {
    let dirs = directories::ProjectDirs::from("", "", "PuttyConfigurator")
        .expect("Failed to get project dirs");
    dirs.config_dir().join("connections.json")
}

pub fn get_config_dir() -> PathBuf {
    let dirs = directories::ProjectDirs::from("", "", "PuttyConfigurator")
        .expect("Failed to get project dirs");
    dirs.config_dir().to_path_buf()
}
