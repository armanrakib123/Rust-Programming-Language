//! # 008_Async_TCP_Server: Async TCP Server with Tokio (টোকিও দিয়ে অ্যাসিঙ্ক টিসিপি সার্ভার)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Tokio এর `TcpListener` দিয়ে হাজারো কনকারেন্ট কানেকশন পরিচালনা।
//!
//! [dependencies]
//! tokio = { version = "1", features = ["full"] }

pub async fn run_async_server() {
    println!("Async TCP Server running on tokio runtime.");
}

fn main() {
    println!("Tokio Async TCP Server specification.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. টাস্ক পার কানেকশন মডেল: প্রতিটি কানেকশনে একটি লাইটওয়েট গ্রিন-থ্রেড (Tokio task) স্পন হয়।
