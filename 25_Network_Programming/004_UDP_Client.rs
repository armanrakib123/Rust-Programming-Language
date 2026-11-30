//! # 004_UDP_Client: UDP Client (ইউডিপি সকেট ও ডেটাগ্রাম প্রেরণ)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - কানেকশনলেস, লো-লেটেন্সি ইউডিপি প্যাকেট পাঠানো।
//!
use std::net::UdpSocket;
use std::io;

pub fn send_udp_ping(target: &str) -> io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.send_to(b"PING", target)?;
    Ok(())
}

fn main() {
    println!("UDP Client ready.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. DNS লুকআপ, ভিডিও স্ট্রিমিং ও অনলাইন গেমিংয়ে টিসিপির হ্যান্ডশেক ওভারহেড এড়াতে UDP ব্যবহৃত হয়।
