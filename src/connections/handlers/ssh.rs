use async_trait::async_trait;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Mutex;

use crate::connections::Connection;
use super::ConnectionHandler;

pub struct SSHHandler {
    connection: Connection,
    stream: Mutex<Option<TcpStream>>,
    connected: Mutex<bool>,
}

impl SSHHandler {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection,
            stream: Mutex::new(None),
            connected: Mutex::new(false),
        }
    }
}

#[async_trait]
impl ConnectionHandler for SSHHandler {
    async fn connect(&self) -> Result<(), String> {
        let addr = format!("{}:{}", self.connection.host, self.connection.port);
        
        match TcpStream::connect(&addr) {
            Ok(stream) => {
                *self.stream.lock().unwrap() = Some(stream);
                *self.connected.lock().unwrap() = true;
                
                // TODO: Implement actual SSH protocol negotiation with russh
                // For now, just TCP connection
                Ok(())
            }
            Err(e) => Err(format!("Failed to connect to {}: {}", addr, e)),
        }
    }
    
    async fn send(&self, data: &str) -> Result<(), String> {
        let mut stream = self.stream.lock().unwrap();
        if let Some(ref mut s) = *stream {
            match s.write_all(data.as_bytes()) {
                Ok(_) => Ok(()),
                Err(e) => Err(format!("Failed to send data: {}", e)),
            }
        } else {
            Err("Not connected".to_string())
        }
    }
    
    async fn receive(&self) -> Result<String, String> {
        let mut stream = self.stream.lock().unwrap();
        if let Some(ref mut s) = *stream {
            let mut buf = [0u8; 1024];
            match s.read(&mut buf) {
                Ok(n) if n > 0 => {
                    Ok(String::from_utf8_lossy(&buf[..n]).to_string())
                }
                Ok(_) => Err("Connection closed".to_string()),
                Err(e) => Err(format!("Failed to receive data: {}", e)),
            }
        } else {
            Err("Not connected".to_string())
        }
    }
    
    async fn disconnect(&self) -> Result<(), String> {
        *self.stream.lock().unwrap() = None;
        *self.connected.lock().unwrap() = false;
        Ok(())
    }
    
    fn is_connected(&self) -> bool {
        *self.connected.lock().unwrap()
    }
}
