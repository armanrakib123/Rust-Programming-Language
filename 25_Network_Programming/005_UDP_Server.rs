//! # 005_UDP_Server: UDP Server (ইউডিপি ডেটাগ্রাম লিসেনার)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - মাল্টিপল সোর্স থেকে আন-অর্ডার্ড ডেটাগ্রাম প্যাকেট রিসিভ করা।
//!
use std::net::UdpSocket;
use std::io;

pub fn start_udp_echo_server(port: u16) -> io::Result<()> {
    let socket = UdpSocket::bind(format!("0.0.0.0:{}", port))?;
    let mut buf = [0u8; 1024];
    let (amt, src) = socket.recv_from(&mut buf)?;
    socket.send_to(&buf[..amt], src)?;
    Ok(())
}

fn main() {
    println!("UDP Echo Server model ready.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. UDP-তে প্যাকেট ড্রপ বা আউট-অফ-অর্ডার আসা স্বাভাবিক; অ্যাপ্লিকেশন লেভেলে সিকোয়েন্স নম্বর ব্যবহার করতে হয়।
