use std::fmt;
use std::net::Ipv4Addr;

/// Represents a single nginx access log line
#[derive(Debug, Clone)]
pub struct LogLine {
    pub ip_address: Ipv4Addr,
    pub timestamp: String,
    pub http_method: String,
    pub http_path: String,
    pub bytes: u32,
    pub http_status: u16,
}

impl LogLine {
    pub fn new(
        ip_address: Ipv4Addr,
        timestamp: &String,
        http_method: &str,
        http_path: &str,
        http_status: u16,
        bytes: u32,
    ) -> Self {
        Self {
            ip_address,
            timestamp: timestamp.clone(),
            http_method: http_method.to_string(),
            http_path: http_path.to_string(),
            http_status,
            bytes,
        }
    }
}

impl fmt::Display for LogLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Standard nginx combined log format:
        // <ip> - - [<timestamp>] "<method> <path> HTTP/1.1" <status> <bytes>
        write!(
            f,
            "{} - - [{}] \"{} {} HTTP/1.1\" {} {}",
            self.ip_address,
            self.timestamp,
            self.http_method,
            self.http_path,
            self.http_status,
            self.bytes
        )
    }
}
