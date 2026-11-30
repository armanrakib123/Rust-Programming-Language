//! # 005: Struct Lifetimes (স্ট্রাক্ট-এ লাইফটাইম ও Zero-Copy Parsing)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! High-throughput সিস্টেমে (যেমন Log Parser, HTTP Header Parser, Protobuf Zero-Copy Decoder)
//! প্রতি সেকেন্ডে মিলিয়ন বার `String` বা `Vec` allocate করলে latency বেড়ে যায়।
//! Struct-এ reference (`&'a str`, `&'a [u8]`) সংরক্ষণ করে আমরা শূন্য heap allocation-এ ডেটা মডেল করতে পারি।
//!
//! ## Core Concepts:
//! - যদি কোনো `struct` বা `enum` একটি reference ধারণ করে, তবে তার definition-এ অবশ্যই
//!   lifetime parameter (`<'a>`) থাকতে হবে।
//! - ইনভারিয়েন্ট: Struct-এর কোনো instance তার ভেতরের reference-কৃত ডেটার চেয়ে বেশি সময় বাঁচতে পারবে না।

/// একটি zero-copy Log Entry যা মূল raw log buffer থেকে কেবল slice ধার করে।
#[derive(Debug, PartialEq)]
struct LogEntry<'a> {
    timestamp: &'a str,
    level: &'a str,
    message: &'a str,
}

impl<'a> LogEntry<'a> {
    /// ফরম্যাট: `"2026-11-27T10:00:00Z | ERROR | Database timeout"`
    /// কোনো `String` তৈরি না করেই তিনটি `&'a str` slice-এ ভেঙে ফেলে।
    fn parse(raw_line: &'a str) -> Option<Self> {
        let mut parts = raw_line.splitn(3, '|');
        let timestamp = parts.next()?.trim();
        let level = parts.next()?.trim();
        let message = parts.next()?.trim();
        if timestamp.is_empty() || level.is_empty() {
            return None;
        }
        Some(LogEntry {
            timestamp,
            level,
            message,
        })
    }

    fn is_error(&self) -> bool {
        self.level == "ERROR"
    }
}

/// Mutable reference ধরে রাখা struct-এর উদাহরণ (যেমন in-place buffer writer)।
struct BufferCursor<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

impl<'a> BufferCursor<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn write_bytes(&mut self, data: &[u8]) -> usize {
        let available = self.buf.len().saturating_sub(self.pos);
        let count = available.min(data.len());
        self.buf[self.pos..self.pos + count].copy_from_slice(&data[..count]);
        self.pos += count;
        count
    }
}

fn main() {
    println!("=== 005: Struct Lifetimes ===");
    let raw = String::from("2026-11-27T10:00:00Z | ERROR | Connection pool exhausted");
    if let Some(entry) = LogEntry::parse(&raw) {
        println!("Parsed Log: {:?}", entry);
        println!("Is Error? {}", entry.is_error());
    }

    let mut memory = [0u8; 16];
    {
        let mut cursor = BufferCursor::new(&mut memory);
        let written = cursor.write_bytes(b"FAANG_RUST");
        println!("Written bytes: {}", written);
    } // `cursor` এখানে drop হয়, ফলে `memory`-এর mutable borrow মুক্ত হয়।
    println!("Buffer content: {:?}", &memory[..10]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_entry_zero_copy_parse() {
        let line = "2026-01-01 | INFO | Server started";
        let parsed = LogEntry::parse(line).unwrap();
        assert_eq!(parsed.timestamp, "2026-01-01");
        assert_eq!(parsed.level, "INFO");
        assert_eq!(parsed.message, "Server started");
        assert!(!parsed.is_error());
    }

    #[test]
    fn test_log_entry_invalid() {
        assert_eq!(LogEntry::parse("malformed log"), None);
        assert_eq!(LogEntry::parse(" | INFO | missing ts"), None);
    }

    #[test]
    fn test_buffer_cursor_write() {
        let mut buf = [0u8; 5];
        let mut cursor = BufferCursor::new(&mut buf);
        assert_eq!(cursor.write_bytes(b"HelloWorld"), 5);
        assert_eq!(&buf, b"Hello");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Struct-এ `'a` রাখলে সেই struct-টি আর `'static` থাকে না; ফলে thread-এ পাঠানো বা
//    long-lived collection-এ রাখা কঠিন হতে পারে। Trade-off: Zero-copy performance vs Ownership ergonomics।
// 2. `Cow<'a, str>` (Clone-on-Write) হলো এমন একটি চমৎকার প্যাটার্ন যেখানে প্রয়োজনে borrow এবং
//    প্রয়োজনে owned `String` উভয়ই রাখা যায়।
// 3. Common Pitfall: Struct-এ `&'a mut` রাখার পর অন্য কোনো কোড দিয়ে মূল ডেটা পড়ার চেষ্টা করা—
//    যতক্ষণ struct বেঁচে থাকবে ততক্ষণ exclusive lock বজায় থাকে।
