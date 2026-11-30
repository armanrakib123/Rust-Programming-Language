//! # 011_HTTP_Client_with_Reqwest: HTTP Client with Reqwest (রিকুয়েস্ট ক্রেট দিয়ে এইচটিটিপি ক্লায়েন্ট)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - JSON রিকোয়েস্ট, হেডার্স, প্রোক্সি এবং অটোমেটিক কানেকশন পুলিং।
//!
//! [dependencies]
//! reqwest = { version = "0.11", features = ["json"] }
//! tokio = { version = "1", features = ["full"] }

fn main() {
    println!("Reqwest HTTP Client architecture.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. সার্ভারে বারবার নতুন `reqwest::Client` তৈরি করবেন না; ১টি ক্লায়েন্ট ইনস্ট্যান্স রিইউজ করুন (কানেকশন পুল বজায় থাকে)।
