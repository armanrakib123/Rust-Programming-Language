//! # 007: String Slicing & Safety
//!
//! এই ফাইলে String Slicing-এর অভ্যন্তরীণ নিয়ম, UTF-8 byte boundary এবং safe slicing methods (`get`, `split_at`) আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Rust-এ `s[0]` indexing **allowed নয়**, কারণ UTF-8 variable-width encoding (1 থেকে 4 bytes per character)।
//! - অসাবধানতাবশত মাঝের byte-এ slice করলে runtime panic হয়—production server crash হতে পারে!
//!
//! ## Core Concepts:
//! - Slicing সবসময় **byte index** অনুযায়ী হয়, character index অনুযায়ী নয়।
//! - Safe slicing-এর জন্য `.get(start..end)` ব্যবহার করুন, যা panic না করে `Option<&str>` দেয়।
//! - `is_char_boundary(idx)` দিয়ে চেক করা যায় index-টি বৈধ UTF-8 boundary কিনা।

/// Safely প্রথম `max_chars` সংখ্যক character নেয় (Byte boundary panic ছাড়াই)
pub fn safe_prefix_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        // nth(max_chars) হলো max_chars-তম character-এর শুরুর byte index
        Some((byte_idx, _)) => &s[..byte_idx],
        // String-এ max_chars বা তার কম character থাকলে পুরো slice-ই safe
        None => s,
    }
}

/// Safe byte-range slicing যা panic-এর বদলে Option দেয়
pub fn safe_byte_slice(s: &str, start: usize, end: usize) -> Option<&str> {
    s.get(start..end)
}

/// Delimiter দিয়ে string-কে দুই ভাগে ভাগ করা (`split_once` Rust 1.52+)
pub fn parse_key_value(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim(), v.trim()))
}

fn main() {
    let ascii = "HelloWorld";
    // ASCII প্রতিটি character 1 byte, তাই 0..5 safe
    println!("ASCII slice [0..5]: {}", &ascii[0..5]);

    // বাংলা বা Emoji multi-byte UTF-8!
    let bangla = "বাংলা"; // প্রতিটি বাংলা বর্ণ UTF-8-এ সাধারণত 3 bytes!
    println!("'{}' মোট bytes: {}, মোট chars: {}", bangla, bangla.len(), bangla.chars().count());

    // প্রথম বাংলা বর্ণ 'ব' নিতে চাইলে 0..3 দিতে হবে (0..1 দিলে PANIC করবে!)
    println!("প্রথম বর্ণ (0..3): {}", &bangla[0..3]);

    // Unsafe index চেক করতে `.get()` ব্যবহার করা সবচেয়ে নিরাপদ
    match safe_byte_slice(bangla, 0, 2) {
        Some(slice) => println!("Valid slice: {}", slice),
        None => println!("Invalid UTF-8 boundary [0..2]: panic এড়ানো গেছে!"),
    }

    // Character সংখ্যা অনুযায়ী নিরাপদ prefix কাটা
    let mixed = "🦀Rustবাংলা";
    println!("প্রথম 5 chars: '{}'", safe_prefix_chars(mixed, 5));

    // split_once দিয়ে config parsing
    if let Some((key, val)) = parse_key_value("port = 8080") {
        println!("Key: '{}', Value: '{}'", key, val);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_byte_slice_rejects_mid_char() {
        let s = "অআ"; // 'অ' = 3 bytes, 'আ' = 3 bytes
        assert_eq!(safe_byte_slice(s, 0, 3), Some("অ"));
        assert_eq!(safe_byte_slice(s, 0, 2), None); // panic হবে না
        assert_eq!(safe_byte_slice(s, 0, 100), None); // out of bounds-এও None
    }

    #[test]
    fn test_safe_prefix_chars() {
        let s = "🚀বাংলাRust";
        assert_eq!(safe_prefix_chars(s, 3), "🚀বা");
        assert_eq!(safe_prefix_chars(s, 0), "");
        assert_eq!(safe_prefix_chars(s, 50), s);
    }

    #[test]
    fn test_parse_key_value() {
        assert_eq!(parse_key_value("host = localhost"), Some(("host", "localhost")));
        assert_eq!(parse_key_value("invalid_line"), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Question: Rust কেন `s[0]` (Direct indexing) অনুমোদন করে না?
//    উত্তর: (ক) Users expect O(1) char access, কিন্তু UTF-8-এ `n`-তম char বের করতে O(n) লাগে।
//    (খ) একটি byte return করলে সেটা valid character নাও হতে পারে (যেমন বাংলা বর্ণের প্রথম byte)।
// 2. User-provided index দিয়ে কখনো `&s[a..b]` লিখবেন না; সর্বদা `s.get(a..b)` ব্যবহার করুন।
// 3. `s.len()` সবসময় **bytes** সংখ্যা দেয়, character সংখ্যা নয়!
