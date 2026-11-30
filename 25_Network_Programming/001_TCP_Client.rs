//! # 001_TCP_Client: TCP Client (টিসিপি ক্লায়েন্ট তৈরি ও ডেটা আদান-প্রদান)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - নেটওয়ার্ক কানেকশন তৈরি, সার্ভারে বাইট স্ট্রিম পাঠানো এবং রেসপন্স রিসিভ করা।
//!
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub struct SimpleTcpClient {
    addr: String,
    timeout: Duration,
}

impl SimpleTcpClient {
    pub fn new(addr: impl Into<String>, timeout_ms: u64) -> Self {
        Self { addr: addr.into(), timeout: Duration::from_millis(timeout_ms) }
    }

    pub fn send_message(&self, message: &str) -> io::Result<String> {
        let mut stream = TcpStream::connect(&self.addr)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        stream.set_nodelay(true)?;

        stream.write_all(message.as_bytes())?;
        
        let mut response = Vec::new();
        let mut buffer = [0u8; 1024];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    response.extend_from_slice(&buffer[..n]);
                    if response.ends_with(b"\n") { break; }
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        Ok(String::from_utf8_lossy(&response).to_string())
    }
}

fn main() {
    println!("TCP Client Ready: 127.0.0.1:8080");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. TCP Socket connection timeout, connection reset (RST), এবং Nagle's algorithm (TCP_NODELAY) হ্যান্ডলিং অত্যন্ত গুরুত্বপূর্ণ।
