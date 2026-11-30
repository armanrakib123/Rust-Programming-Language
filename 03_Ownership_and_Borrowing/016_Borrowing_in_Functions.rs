//! # Topic: Borrowing in Functions (ফাংশনে বরোয়িং প্যাটার্ন ও Deref Coercion)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Idiomatic Rust API-তে ফাংশনগুলো সাধারণত ownership না নিয়ে borrow করে (`&T` / `&mut T`)।
//! - সঠিক parameter type বাছাই (`&str` vs `&String`, `&[T]` vs `&Vec<T>`, `AsRef<str>`)
//!   লাইব্রেরি API-কে অপ্রয়োজনীয় allocation ছাড়া অনেক বেশি ব্যবহারযোগ্য করে তোলে।
//!
//! ## Core Concepts:
//! - Immutable borrow parameter (`&str`, `&[T]`)
//! - Mutable borrow parameter (`&mut Vec<T>`, `&mut [T]`)
//! - Returning a borrow tied to an input borrow (`fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`)

/// দুইটি string slice-এর মধ্যে বড়টি রিটার্ন করে (কোনো String allocation ছাড়াই!)।
pub fn longer_str<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Mutable borrow নিয়ে কেবল valid positive সংখ্যাগুলো রাখে এবং বাদ দেওয়া সংখ্যাগুলোর গণনা দেয়।
pub fn retain_positives(nums: &mut Vec<i32>) -> usize {
    let before = nums.len();
    nums.retain(|&x| x > 0);
    before - nums.len()
}

/// একাধিক immutable borrow এবং একটি output buffer (`&mut String`) pattern:
/// ফাংশনের ভেতরে বারবার `String` allocate না করে caller-এর দেওয়া buffer-এ লেখা (Zero-allocation API)।
pub fn format_full_name_into(first: &str, last: &str, out: &mut String) {
    out.clear();
    out.push_str(first.trim());
    out.push(' ');
    out.push_str(last.trim());
}

fn main() {
    let s1 = String::from("Distributed Systems");
    let s2 = "Rust";
    // `&String` স্বয়ংক্রিয়ভাবে `&str`-এ coerce হয়
    println!("Longer: {}", longer_str(&s1, s2));

    let mut scores = vec![10, -3, 25, 0, -8, 40];
    let removed = retain_positives(&mut scores);
    println!("Positives: {:?} (removed {} items)", scores, removed);

    // Caller buffer reuse
    let mut name_buf = String::with_capacity(64);
    format_full_name_into("  Ada  ", " Lovelace ", &mut name_buf);
    println!("Formatted name: '{}'", name_buf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longer_str() {
        assert_eq!(longer_str("abc", "xy"), "abc");
        assert_eq!(longer_str("hi", "hello"), "hello");
    }

    #[test]
    fn test_retain_positives() {
        let mut v = vec![-1, 0, 5, -2, 8];
        let removed = retain_positives(&mut v);
        assert_eq!(removed, 3);
        assert_eq!(v, vec![5, 8]);
    }

    #[test]
    fn test_format_into_buffer() {
        let mut buf = String::from("garbage");
        format_full_name_into("Alan", "Turing", &mut buf);
        assert_eq!(buf, "Alan Turing");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Out-Parameter Pattern for Latency-Critical Code: High-throughput parser বা
//    serializer-এ `fn parse(...) -> String` প্রতিবার heap allocate করে; তার বদলে
//    `fn parse_into(..., out: &mut String)` দিলে caller একটি buffer বারবার reuse করতে পারে!
// 2. Avoid `&String` / `&Vec<T>` in Signatures: Google/Clippy lint সবসময় সতর্ক করে যে
//    `&String`-এর বদলে `&str` এবং `&Vec<T>`-এর বদলে `&[T]` নিতে (কারণ Deref coercion একমুখী)।
