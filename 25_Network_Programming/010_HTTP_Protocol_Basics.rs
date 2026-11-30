//! # 010_HTTP_Protocol_Basics: HTTP Protocol Basics (এইচটিটিপি প্রোটোকল ও রিকোয়েস্ট পার্সিং)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - HTTP/1.1 রিকোয়েস্ট ও রেসপন্স ফরম্যাট, মেথড, হেডার্স ও বডি।
//!
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
}

impl HttpRequest {
    pub fn parse(raw: &str) -> Option<Self> {
        let mut lines = raw.lines();
        let first_line = lines.next()?;
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() == 3 {
            Some(Self {
                method: parts[0].to_string(),
                path: parts[1].to_string(),
                version: parts[2].to_string(),
            })
        } else {
            None
        }
    }
}

fn main() {
    let req = HttpRequest::parse("GET /index.html HTTP/1.1\r\nHost: example.com").unwrap();
    println!("Method: {}, Path: {}", req.method, req.path);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. HTTP Keep-Alive ও Chunked Transfer Encoding পার্সিংয়ের নিয়মাবলী।
