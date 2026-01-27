use async_trait::async_trait;
use std::sync::Arc;

use crate::connections::{Connection, ConnectionType};

pub mod ssh;
pub mod telnet;
pub mod serial;

/// Trait for handling different connection types
#[async_trait]
pub trait ConnectionHandler: Send + Sync {
    /// Establish connection to remote host
    async fn connect(&self) -> Result<(), String>;
    
    /// Send data to remote host
    async fn send(&self, data: &str) -> Result<(), String>;
    
    /// Receive data from remote host
    async fn receive(&self) -> Result<String, String>;
    
    /// Close the connection
    async fn disconnect(&self) -> Result<(), String>;
    
    /// Check if connection is active
    fn is_connected(&self) -> bool;
}

/// Factory function to create appropriate handler based on connection type
pub fn create_handler(connection: Connection) -> Result<Arc<dyn ConnectionHandler>, String> {
    match connection.connection_type {
        ConnectionType::SSH => {
            Ok(Arc::new(ssh::SSHHandler::new(connection)))
        }
        ConnectionType::Telnet => {
            Ok(Arc::new(telnet::TelnetHandler::new(connection)))
        }
        ConnectionType::Serial => {
            Ok(Arc::new(serial::SerialHandler::new(connection)))
        }
    }
}

