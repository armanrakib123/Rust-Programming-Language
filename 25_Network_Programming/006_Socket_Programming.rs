//! # 006_Socket_Programming: Low-Level Socket Options (সোকেট অপশনস — SO_REUSEADDR, KeepAlive)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - সোকেট লেভেলে টাইমআউট, বাফার সাইজ এবং পোর্ট রিইউজ সেট করা।
//!
use std::net::TcpStream;

pub fn configure_socket(stream: &TcpStream) -> std::io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_ttl(64)?;
    Ok(())
}

fn main() {
    println!("Socket option configuration ready.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. TIME_WAIT অবস্থায় পোর্ট বাইন্ড ফেইল ঠেকাতে `SO_REUSEADDR` অপরিহার্য।
