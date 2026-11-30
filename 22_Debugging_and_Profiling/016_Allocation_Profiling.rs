//! # 016: Allocation Profiling (অপ্রয়োজনীয় হিপ অ্যালোকেশন খোঁজা ও কমানো)
//!
//! ## Core Concepts:
//! - সার্ভার হট-পাথে প্রতিটি request-এ `format!`, `.to_string()`, `Vec::new()` করলে allocator
//!   lock contention ও CPU খরচ বাড়ে।
//! - সমাধান: `&str` borrowing, `Cow<'a, str>`, `String::with_capacity`, বা `Write` trait-এ সরাসরি লেখা!

use std::fmt::Write;

/// Bad: প্রতিটি call-এ অন্তত ২-৩টি temporary String allocate করে
pub fn format_tags_allocating(tags: &[&str]) -> String {
    let parts: Vec<String> = tags.iter().map(|t| format!("#{}", t)).collect();
    parts.join(" ")
}

/// Good: ঠিক একবারই buffer allocate করে (অথবা caller-এর buffer পুনর্ব্যবহার করে!)
pub fn format_tags_zero_waste(tags: &[&str], out: &mut String) {
    out.clear();
    for (i, t) in tags.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "#{}", t);
    }
}

fn main() {
    let tags = ["rust", "faang", "systems"];
    let mut buf = String::with_capacity(64);
    format_tags_zero_waste(&tags, &mut buf);
    assert_eq!(buf, format_tags_allocating(&tags));
    println!("Formatted without extra allocs: {}", buf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_waste_formatting() {
        let mut buf = String::new();
        format_tags_zero_waste(&["a", "b"], &mut buf);
        assert_eq!(buf, "#a #b");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `.collect::<Vec<_>>().join(...)` হলো একটি classic allocation anti-pattern যখন আপনি সরাসরি
//    একটি single `String` buffer-এ `write!` করতে পারেন!
