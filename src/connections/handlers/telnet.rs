use async_trait::async_trait;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Mutex;

use crate::connections::Connection;
use super::ConnectionHandler;

pub struct TelnetHandler {
    connection: Connection,
    stream: Mutex<Option<TcpStream>>,
    connected: Mutex<bool>,
}

impl TelnetHandler {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection,
            stream: Mutex::new(None),
            connected: Mutex::new(false),
        }
    }
}

#[async_trait]
impl ConnectionHandler for TelnetHandler {
    async fn connect(&self) -> Result<(), String> {
        let addr = format!("{}:{}", self.connection.host, self.connection.port);
        
        match TcpStream::connect(&addr) {
            Ok(stream) => {
                // Telnet negotiation can be added here
                *self.stream.lock().unwrap() = Some(stream);
                *self.connected.lock().unwrap() = true;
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
            let mut buffer = [0; 4096];
            match s.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    Ok(String::from_utf8_lossy(&buffer[..n]).to_string())
                }
                Ok(_) => {
                    *self.connected.lock().unwrap() = false;
                    Err("Connection closed".to_string())
                }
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
