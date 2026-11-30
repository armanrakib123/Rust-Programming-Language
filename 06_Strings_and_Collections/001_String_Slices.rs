//! # 001: String Slices (`&str`)
//!
//! এই ফাইলে আমরা Rust-এর String Slice (`&str`) সম্পর্কে বিস্তারিত শিখব।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `&str` হলো Zero-cost abstraction: এটি কোনো নতুন Heap allocation করে না, শুধু pointer + length (Fat Pointer = 16 bytes on 64-bit) ধরে রাখে।
//! - Google/Meta-এর High-throughput parser বা network server-এ অপ্রয়োজনীয় `String` clone এড়িয়ে `&str` ব্যবহার করলে Latency ও Memory footprint উল্লেখযোগ্যভাবে কমে।
//!
//! ## Core Concepts:
//! - String Literal (`"hello"`) সবসময় `'static` lifetime-এর `&'static str` হয়, যা Binary-র read-only data segment-এ থাকে।
//! - `&String` স্বয়ংক্রিয়ভাবে `&str`-এ Deref coercion হয়।
//! - `Time Complexity`: Slice তৈরি করা `O(1)` (শুধু pointer ও byte length কপি হয়)।

/// একটি `&str` slice থেকে প্রথম শব্দটি খুঁজে বের করে (Zero-allocation)।
/// Space না থাকলে পুরো string slice-টিই return করে।
pub fn first_word(s: &str) -> &str {
    // String-কে raw UTF-8 bytes-এ রূপান্তর করছি O(1)-এ
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        // ASCII space (b' ') পেলেই ওই index পর্যন্ত slice return করব
        if item == b' ' {
            return &s[0..i];
        }
    }

    // কোনো space না থাকলে পুরো slice ফেরত দাও
    s
}

/// কোনো log line-এ prefix আছে কিনা চেক করে prefix বাদ দিয়ে বাকি slice দেয়।
pub fn strip_log_prefix<'a>(line: &'a str, prefix: &str) -> &'a str {
    // strip_prefix Rust 1.45+ থেকে available, যা safely Option<&str> দেয়
    line.strip_prefix(prefix).unwrap_or(line)
}

/// String এবং &str উভয়ই গ্রহণ করতে পারে এমন idiomatic function
pub fn count_ascii_uppercase(text: &str) -> usize {
    text.bytes().filter(|b| b.is_ascii_uppercase()).count()
}

fn main() {
    // String literal-এর type হলো &'static str
    let greeting: &'static str = "Hello FAANG Engineers";
    let word = first_word(greeting);
    println!("প্রথম শব্দ: '{}'", word);

    // Heap-allocated String থেকেও &str slice নেওয়া যায় (Deref coercion)
    let owned = String::from("Google Rust Systems");
    println!("Owned String থেকে প্রথম শব্দ: '{}'", first_word(&owned));
    println!("Uppercase count: {}", count_ascii_uppercase(&owned));

    // Log parsing উদাহরণ (কোনো Heap allocation ছাড়াই)
    let log = "[INFO] Server started on port 8080";
    let clean_msg = strip_log_prefix(log, "[INFO] ");
    println!("Clean Log: {}", clean_msg);

    // Fat Pointer-এর size যাচাই (Pointer 8 bytes + Length 8 bytes = 16 bytes)
    println!("Size of &str: {} bytes", std::mem::size_of::<&str>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_word_normal_and_edge_cases() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
        assert_eq!(first_word(" leading"), "");
    }

    #[test]
    fn test_strip_log_prefix() {
        assert_eq!(strip_log_prefix("[ERR] Disk full", "[ERR] "), "Disk full");
        assert_eq!(strip_log_prefix("Normal message", "[ERR] "), "Normal message");
    }

    #[test]
    fn test_deref_coercion_with_string() {
        let s = String::from("RustLang");
        assert_eq!(count_ascii_uppercase(&s), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Function parameter হিসেবে সবসময় `&String`-এর বদলে `&str` নিন; এতে caller `&String`, `&str`,
//    এবং string literal সবকিছুই pass করতে পারবে (Deref Coercion)।
// 2. Pitfall: `&s[0..1]` সরাসরি byte index-এ slice করে, তাই multi-byte UTF-8 (যেমন বাংলা বর্ণ)
//    হলে code panic করতে পারে! সবসময় UTF-8 char boundary মাথায় রাখুন।
// 3. `sizeof(&str)` হলো `2 * usize` (Fat pointer), যেখানে `sizeof(&u8)` হলো `1 * usize`।
