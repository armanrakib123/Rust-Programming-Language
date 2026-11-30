//! # 020: File I/O Mini Project — Fast Structured Log File Rotation & Ingestion Engine
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! Buffered I/O, PathBuf, JSON-style serialization, এবং File Size based Log Rotation
//! একসাথে সমন্বয় করে একটি প্রডাকশন-গ্রেড লগ রাইটার তৈরি করা।

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct RollingLogger {
    base_dir: PathBuf,
    max_bytes_per_file: u64,
    current_file_idx: u32,
    current_writer: Option<BufWriter<File>>,
    current_size: u64,
}

impl RollingLogger {
    pub fn new(base_dir: PathBuf, max_bytes_per_file: u64) -> io::Result<Self> {
        fs::create_dir_all(&base_dir)?;
        let mut logger = Self {
            base_dir,
            max_bytes_per_file,
            current_file_idx: 0,
            current_writer: None,
            current_size: 0,
        };
        logger.rotate()?;
        Ok(logger)
    }

    fn file_path(&self, idx: u32) -> PathBuf {
        self.base_dir.join(format!("app_{:04}.log", idx))
    }

    fn rotate(&mut self) -> io::Result<()> {
        if let Some(mut w) = self.current_writer.take() {
            w.flush()?;
        }
        self.current_file_idx += 1;
        let path = self.file_path(self.current_file_idx);
        let file = OpenOptions::new().create(true).write(true).truncate(true).open(path)?;
        self.current_writer = Some(BufWriter::new(file));
        self.current_size = 0;
        Ok(())
    }

    pub fn log(&mut self, level: &str, message: &str) -> io::Result<()> {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let entry = format!("{{\"time\":{},\"level\":\"{}\",\"msg\":\"{}\"}}\n", ts, level, message);
        let bytes = entry.as_bytes();

        if self.current_size + (bytes.len() as u64) > self.max_bytes_per_file {
            self.rotate()?;
        }

        if let Some(writer) = self.current_writer.as_mut() {
            writer.write_all(bytes)?;
            self.current_size += bytes.len() as u64;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        if let Some(w) = self.current_writer.as_mut() {
            w.flush()?;
        }
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let temp_log_dir = std::env::temp_dir().join("faang_logger_demo");
    let mut logger = RollingLogger::new(temp_log_dir.clone(), 150)?;

    for i in 1..=5 {
        logger.log("INFO", &format!("Log message payload {}", i))?;
    }
    logger.flush()?;

    println!("Logs written to: {:?}", temp_log_dir);
    // Cleanup
    let _ = fs::remove_dir_all(temp_log_dir);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_rotation() {
        let test_dir = std::env::temp_dir().join("test_rot_logs");
        let mut logger = RollingLogger::new(test_dir.clone(), 100).unwrap();
        logger.log("INFO", "Short msg").unwrap();
        logger.log("WARN", "This is a longer message that definitely triggers file rotation").unwrap();
        logger.flush().unwrap();

        assert!(logger.current_file_idx >= 2);
        let _ = fs::remove_dir_all(test_dir);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Buffered I/O Flushing: `BufWriter`-এ ডেটা রাইট করার পর প্রোগ্রাম অপ্রত্যাশিতভাবে ক্র্যাশ করলে
//    বাফারের ডেটা ডিস্কে নাও যেতে পারে। ক্রিটিক্যাল অডিট লগে নির্দিষ্ট ইন্টারভালে `flush()` নিশ্চিত করতে হয়।
