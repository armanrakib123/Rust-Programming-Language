//! # 009_Async_TCP_Client: Async TCP Client with Tokio (অ্যাসিঙ্ক টিসিপি ক্লায়েন্ট)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - অ্যাসিঙ্ক রিড/রাইট এবং টাইমআউট বাজেট সহযোগে মাইক্রোসার্ভিস ক্লায়েন্ট।
//!
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }

fn main() {
    println!("Async TCP Client architecture.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কানেকশন টাইমআউট ও রিকোয়েস্ট টাইমআউট আলাদাভাবে কনফিগার করতে হয়।
