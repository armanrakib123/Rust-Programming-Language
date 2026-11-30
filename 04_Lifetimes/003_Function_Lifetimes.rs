//! # 003: Function Lifetimes (ফাংশন সিগনেচারে লাইফটাইম)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Production কোডে প্রায় প্রতিটি parser, zero-copy tokenizer, ও config reader ফাংশন
//! input slice নিয়ে তার ভেতরের একটি অংশ (sub-slice) return করে—কোনো heap allocation ছাড়াই!
//! ফাংশন সিগনেচারে সঠিকভাবে lifetime parameter ব্যবহার করতে পারা zero-copy Rust-এর মূল চাবিকাঠি।
//!
//! ## Core Concepts:
//! - Output reference-এর lifetime অবশ্যই কোনো না কোনো input parameter-এর lifetime-এর সাথে যুক্ত
//!   থাকতে হবে (অথবা `'static` হতে হবে)।
//! - যে parameter return-এর সাথে সম্পর্কিত নয়, তার lifetime return type-এর সাথে বাঁধা উচিত নয়।

/// একটি key-value string (যেমন `"port=8080"`) থেকে value অংশটি zero-copy slice হিসেবে ফেরত দেয়।
/// এখানে input `line`-এর lifetime `'a`, এবং return করা `Option<&'a str>`-এর lifetime-ও `'a`।
/// Time Complexity: O(N), Space Complexity: O(1) (কোনো নতুন `String` allocate হয়নি)।
fn extract_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    // লক্ষ্য করুন: `key`-এর lifetime `'a` দেওয়ার দরকার নেই, কারণ `key` return-এ ব্যবহৃত হচ্ছে না!
    let mut parts = line.splitn(2, '=');
    let k = parts.next()?.trim();
    let v = parts.next()?.trim();
    if k == key {
        Some(v)
    } else {
        None
    }
}

/// একাধিক parameter থাকলেও কেবল যেটি return হবে তার সাথেই `'a` বাঁধা ভালো অভ্যাস।
/// `prefix` শুধু match করার জন্য ব্যবহৃত হচ্ছে, তাই এর নিজস্ব independent lifetime আছে।
fn strip_prefix_safe<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

/// দুইটি slice থেকে common prefix বের করা: প্রথমটির slice ফেরত দেয়।
fn common_prefix<'a>(first: &'a str, second: &str) -> &'a str {
    let mut byte_end = 0;
    for (c1, c2) in first.chars().zip(second.chars()) {
        if c1 == c2 {
            byte_end += c1.len_utf8();
        } else {
            break;
        }
    }
    &first[..byte_end]
}

fn main() {
    println!("=== 003: Function Lifetimes ===");
    let config_line = "timeout_ms = 2500";
    if let Some(val) = extract_value(config_line, "timeout_ms") {
        println!("Extracted config value: {}", val);
    }

    let endpoint = "/api/v1/users";
    let trimmed = {
        // `prefix` এখানে অস্থায়ী (inner scope), তবুও `trimmed` বাইরে টিকে থাকবে
        // কারণ `trimmed`-এর lifetime কেবল `endpoint`-এর সাথে বাঁধা!
        let prefix = String::from("/api/v1");
        strip_prefix_safe(endpoint, &prefix)
    };
    println!("Trimmed endpoint: {}", trimmed);

    println!("Common prefix: '{}'", common_prefix("microservices", "microkernel"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_value() {
        assert_eq!(extract_value("host = localhost", "host"), Some("localhost"));
        assert_eq!(extract_value("host = localhost", "port"), None);
        assert_eq!(extract_value("invalid_line", "host"), None);
    }

    #[test]
    fn test_strip_prefix_independent_lifetime() {
        let full = "google_cloud_run";
        let res;
        {
            let p = String::from("google_");
            res = strip_prefix_safe(full, &p);
        }
        assert_eq!(res, "cloud_run");
    }

    #[test]
    fn test_common_prefix_utf8() {
        assert_eq!(common_prefix("বাংলাদেশ", "বাংলা"), "বাংলা");
        assert_eq!(common_prefix("abc", "xyz"), "");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Over-constraining lifetimes: যদি `strip_prefix_safe<'a>(text: &'a str, prefix: &'a str) -> &'a str`
//    লিখতেন, তবে `prefix` ছোট scope-এ থাকলে `trimmed`-কে বাইরে ব্যবহার করা যেত না!
//    তাই কেবল যা return হচ্ছে, সেই input-এর সাথেই `'a` বাঁধুন।
// 2. UTF-8 slicing pitfall: Rust-এ string slice byte index-এ হয়। `c.len_utf8()` ব্যবহার না করে
//    char count দিয়ে slice করলে বাংলা বা emoji text-এ runtime panic হবে!
