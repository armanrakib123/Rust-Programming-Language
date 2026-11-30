//! # 013_WebSocket_Client: WebSocket Client (ওয়েবসকেট ক্লায়েন্ট)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - দ্বিমুখী ফুল-ডুপ্লেক্স রিয়েল-টাইম কানেকশন স্ট্যাবলিশ করা।
//!
//! [dependencies]
//! tokio-tungstenite = "0.20"

fn main() {
    println!("WebSocket Client architecture.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. HTTP Upgrade হ্যান্ডশেক (`Connection: Upgrade`, `Upgrade: websocket`) দিয়ে কানেকশন শুরু হয়।
