//! # 013: Zero-Copy Processing (জিরো-কপি পার্সিং ও স্ট্রিম প্রসেসিং)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - High-throughput network parsers (HTTP headers, JSON, Protobuf, Log ingestion)-এ ইনপুট
//!   বাফার থেকে প্রতিটি ফিল্ড নতুন `String`-এ কপি না করে `&'a str` বা `&'a [u8]` হিসেবে borrow
//!   করলে throughput GB/s-এ পৌঁছে যায়!

#[derive(Debug, PartialEq)]
pub struct ParsedHttpLine<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub version: &'a str,
}

/// একটিও Heap Allocation ছাড়াই HTTP Request Line পার্স করা (`'a` input buffer থেকে borrow করে!)
pub fn parse_request_line<'a>(line: &'a str) -> Option<ParsedHttpLine<'a>> {
    let mut parts = line.trim().split(' ');
    let method = parts.next()?;
    let path = parts.next()?;
    let version = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    Some(ParsedHttpLine { method, path, version })
}

fn main() {
    let raw_packet = String::from("GET /api/v1/health HTTP/1.1\r\n");
    let parsed = parse_request_line(&raw_packet).unwrap();
    println!("Zero-copy parsed: {:?}", parsed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_copy_parser() {
        let req = "POST /orders HTTP/1.1";
        let p = parse_request_line(req).unwrap();
        assert_eq!(p.method, "POST");
        assert_eq!(p.path, "/orders");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Serde Zero-Copy Deserialization: `#[serde(borrow)]` দিয়ে `&'a str` ফিল্ডে Deserialize করলে
//    input JSON buffer থেকেই slice পয়েন্ট করে, ফলে allocation প্রায় শূন্য হয়ে যায় (`bytes` crate ও `nom` একই নীতিতে চলে)!
