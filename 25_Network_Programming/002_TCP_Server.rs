//! # 002_TCP_Server: TCP Server (টিসিপি লিসেনার ও বেসিক সার্ভার)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - TcpListener দিয়ে নির্দিষ্ট পোর্টে ইনকামিং কানেকশন রিসিভ ও প্রসেস করা।
//!
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};

pub fn handle_client(mut stream: TcpStream) -> io::Result<()> {
    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;
    if bytes_read > 0 {
        let received = String::from_utf8_lossy(&buffer[..bytes_read]);
        let reply = format!("ACK: {}", received);
        stream.write_all(reply.as_bytes())?;
    }
    Ok(())
}

fn main() {
    println!("Server listener model initialized.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Syn backlog queue সাইজ ও সোকেট ফাইল ডেসক্রিপ্টর লিমিটেশন কনকারেন্ট সিস্টেমে গুরুত্বপূর্ণ।
