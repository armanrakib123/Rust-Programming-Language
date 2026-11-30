//! # 019: Memory Optimization (Small String, Buffer Reuse, Arena Allocation)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - সার্ভার হট-পাথে অপ্রয়োজনীয় `clone()` ও ছোট ছোট heap allocation (যেমন প্রতি লগ লাইনে
//!   নতুন `String`) বন্ধ করলে p99 latency অর্ধেকে নেমে আসে।
//!
//! ## Core Techniques:
//! - Buffer reuse (`buf.clear()` + `write!`)
//! - `Cow<'a, str>` দিয়ে প্রয়োজন ছাড়া allocation না করা
//! - `Vec::with_capacity` দিয়ে reallocation এড়ানো

use std::borrow::Cow;
use std::fmt::Write;

/// Bad: প্রতিবার নতুন String allocate করে; Good: বিদ্যমান buffer পুনর্ব্যবহার করে।
pub fn format_log_reused(buf: &mut String, user_id: u64, status: u16) {
    buf.clear(); // Capacity ধরে রেখে length 0 করে!
    let _ = write!(buf, "user={} status={}", user_id, status);
}

/// Zero-copy when clean, allocate only when escaping needed (`Cow`)।
pub fn sanitize_input(input: &str) -> Cow<'_, str> {
    if !input.contains('\n') {
        Cow::Borrowed(input) // কোনো Heap allocation নেই!
    } else {
        Cow::Owned(input.replace('\n', " "))
    }
}

fn main() {
    let mut reusable = String::with_capacity(128);
    for i in 1..=3 {
        format_log_reused(&mut reusable, i, 200);
        println!("Log: {}", reusable);
    }

    println!("Borrowed: {:?}", matches!(sanitize_input("clean_text"), Cow::Borrowed(_)));
    println!("Owned: {:?}", matches!(sanitize_input("line1\nline2"), Cow::Owned(_)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_reuse_keeps_capacity() {
        let mut buf = String::with_capacity(64);
        let cap = buf.capacity();
        format_log_reused(&mut buf, 42, 201);
        assert_eq!(buf, "user=42 status=201");
        assert_eq!(buf.capacity(), cap);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `smallvec`, `compact_str`, এবং `bumpalo` (Arena allocator) crates production Rust
//    services (যেমন `rustc`, `swc`, `ripgrep`)-এ ব্যাপকভাবে ব্যবহৃত হয়।
