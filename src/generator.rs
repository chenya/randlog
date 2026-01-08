use crate::error::{LogGeneratorError, RandLogError};
use crate::log_line::LogLine;
use crate::models::{HttpMethods, HttpPaths, HttpStatusCodes, IpAddressPool};
use chrono::Local;
use rand::Rng;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use tracing::{debug, info};
/// Generates realistic nginx access logs
pub struct LogGenerator {
    ip_pool: IpAddressPool,
    timestamp: String,
    is_weighted: bool,
}

impl LogGenerator {
    pub fn new(num_ips: u32, ip_range: &str, is_weighted: bool) -> Result<Self, RandLogError> {
        let timestamp = Local::now().format("%d/%b/%Y:%H:%M:%S %z").to_string();
        let ip_pool = IpAddressPool::new(num_ips, ip_range)?;
        Ok(Self {
            ip_pool,
            timestamp,
            is_weighted,
        })
    }

    /// Generate a single random log line
    fn generate_log_line(&self) -> Result<LogLine, RandLogError> {
        let mut rng = rand::rng();

        let logline = match self.is_weighted {
            false => LogLine::new(
                self.ip_pool.random(&mut rng)?,
                &self.timestamp,
                HttpMethods::random(&mut rng),
                HttpPaths::random(&mut rng),
                HttpStatusCodes::random(&mut rng),
                rng.random_range(0..10240),
            ),
            true => LogLine::new(
                self.ip_pool.random(&mut rng)?,
                &self.timestamp,
                HttpMethods::random_weighted(&mut rng),
                HttpPaths::random_weighted(&mut rng),
                HttpStatusCodes::random_weighted(&mut rng),
                rng.random_range(0..10240),
            ),
        };
        Ok(logline)
    }

    /// Write multiple log lines to a file with batching
    pub fn write_to_file(&mut self, path: &str, count: u32) -> Result<(), RandLogError> {
        if path == "-" {
            for _ in 0..count {
                let logline = self.generate_log_line()?;
                println!("{}", logline);
            }
            return Ok(());
        }

        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(path)
            .map_err(LogGeneratorError::Io)?;

        let mut writer = BufWriter::new(file);
        const BUFFER_SIZE: u32 = 100;

        for batch_num in 0..((count + BUFFER_SIZE - 1) / BUFFER_SIZE) {
            let batch_start = batch_num * BUFFER_SIZE;
            let batch_end = std::cmp::min(batch_start + BUFFER_SIZE, count);
            let batch_len = batch_end - batch_start;

            debug!("Writing batch {} ({} lines)", batch_num, batch_len);

            for _ in 0..batch_len {
                let log_line = self.generate_log_line()?;
                writeln!(writer, "{}", log_line).map_err(LogGeneratorError::Io)?;
            }

            writer.flush().map_err(LogGeneratorError::Io)?;
        }

        info!("Wrote {} log lines to {}", count, path);
        Ok(())
    }
}

impl Default for LogGenerator {
    fn default() -> Self {
        Self {
            ip_pool: IpAddressPool::default(),
            timestamp: Local::now().format("%d/%b/%Y:%H:%M:%S %z").to_string(),
            is_weighted: false,
        }
    }
}
