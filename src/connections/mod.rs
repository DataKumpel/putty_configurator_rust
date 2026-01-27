use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod handlers;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub connection_type: ConnectionType,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub timeout: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ConnectionType {
    SSH,
    Telnet,
    Serial,
}

impl std::fmt::Display for ConnectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConnectionType::SSH => write!(f, "SSH"),
            ConnectionType::Telnet => write!(f, "Telnet"),
            ConnectionType::Serial => write!(f, "Serial"),
        }
    }
}

impl Connection {
    pub fn new(name: String, connection_type: ConnectionType, host: String, port: u16) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            description: None,
            connection_type,
            host,
            port,
            username: None,
            password: None,
            timeout: 30,
        }
    }

    pub fn with_credentials(mut self, username: String, password: String) -> Self {
        self.username = Some(username);
        self.password = Some(password);
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_timeout(mut self, timeout: u32) -> Self {
        self.timeout = timeout;
        self
    }
}

#[async_trait::async_trait]
pub trait ConnectionHandler: Send + Sync {
    async fn connect(&self, connection: &Connection) -> Result<(), String>;
    async fn disconnect(&self) -> Result<(), String>;
    async fn send(&self, data: &str) -> Result<(), String>;
    async fn receive(&self) -> Result<String, String>;
}
