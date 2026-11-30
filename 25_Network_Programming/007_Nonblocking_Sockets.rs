//! # 007_Nonblocking_Sockets: Nonblocking Sockets (নন-ব্লকিং সোকেটস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - থ্রেড ব্লক না করে সোকেট পোলিং ও `WouldBlock` এরর হ্যান্ডলিং।
//!
use std::net::TcpListener;
use std::io::{self, ErrorKind};

pub fn check_incoming_nonblocking(listener: &TcpListener) -> io::Result<()> {
    listener.set_nonblocking(true)?;
    match listener.accept() {
        Ok((_stream, addr)) => println!("Client connected: {}", addr),
        Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
            // কোনো ক্লায়েন্ট নেই, থ্রেড অন্য কাজ করতে পারবে
        }
        Err(e) => return Err(e),
    }
    Ok(())
}

fn main() {
    println!("Nonblocking socket polling ready.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. অ্যাসিঙ্ক রানটাইম (Mio, Tokio) এই নন-ব্লকিং সোকেট এবং epoll-এর ওপর দাঁড়িয়ে আছে।
