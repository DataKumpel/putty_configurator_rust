use async_trait::async_trait;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Mutex;
use std::time::Duration;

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
            Ok(mut stream) => {
                // Set read timeout to avoid blocking
                let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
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
                    let response = String::from_utf8_lossy(&buffer[..n]).to_string();
                    Ok(response)
                }
                Ok(_) => {
                    *self.connected.lock().unwrap() = false;
                    Err("Connection closed".to_string())
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                    // Timeout - no data available, return empty
                    Ok(String::new())
                }
                Err(e) => {
                    // Only fail on real errors
                    if s.take_error().is_ok() {
                        Ok(String::new())
                    } else {
                        Err(format!("Failed to receive data: {}", e))
                    }
                }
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
