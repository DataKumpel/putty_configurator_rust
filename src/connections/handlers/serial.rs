use async_trait::async_trait;
use std::io::{Read, Write};
use std::time::Duration;
use std::sync::Mutex;

use crate::connections::Connection;
use super::ConnectionHandler;

pub struct SerialHandler {
    connection: Connection,
    port: Mutex<Option<Box<dyn serialport::SerialPort>>>,
    connected: Mutex<bool>,
}

impl SerialHandler {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection,
            port: Mutex::new(None),
            connected: Mutex::new(false),
        }
    }
}

#[async_trait]
impl ConnectionHandler for SerialHandler {
    async fn connect(&self) -> Result<(), String> {
        // Parse port from connection.port field for serial connections
        let baud_rate = self.connection.port as u32;
        
        match serialport::new(&self.connection.host, baud_rate)
            .timeout(Duration::from_secs(self.connection.timeout as u64))
            .open()
        {
            Ok(port) => {
                *self.port.lock().unwrap() = Some(port);
                *self.connected.lock().unwrap() = true;
                Ok(())
            }
            Err(e) => Err(format!("Failed to open serial port {}: {}", self.connection.host, e)),
        }
    }
    
    async fn send(&self, data: &str) -> Result<(), String> {
        let mut port = self.port.lock().unwrap();
        if let Some(ref mut p) = *port {
            match p.write_all(data.as_bytes()) {
                Ok(_) => Ok(()),
                Err(e) => Err(format!("Failed to send data: {}", e)),
            }
        } else {
            Err("Serial port not open".to_string())
        }
    }
    
    async fn receive(&self) -> Result<String, String> {
        let mut port = self.port.lock().unwrap();
        if let Some(ref mut p) = *port {
            let mut buffer = [0; 4096];
            match p.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    Ok(String::from_utf8_lossy(&buffer[..n]).to_string())
                }
                Ok(_) => {
                    *self.connected.lock().unwrap() = false;
                    Err("Serial port closed".to_string())
                }
                Err(e) => Err(format!("Failed to receive data: {}", e)),
            }
        } else {
            Err("Serial port not open".to_string())
        }
    }
    
    async fn disconnect(&self) -> Result<(), String> {
        *self.port.lock().unwrap() = None;
        *self.connected.lock().unwrap() = false;
        Ok(())
    }
    
    fn is_connected(&self) -> bool {
        *self.connected.lock().unwrap()
    }
}
