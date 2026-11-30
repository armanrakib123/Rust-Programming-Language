//! # Topic: `if` Expressions (`if` এক্সপ্রেশন)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Rust একটি expression-oriented language। `if` শুধু একটি statement নয়, এটি একটি
//!   expression যা value রিটার্ন করতে পারে (যেমন C/Java-র ternary `?:`-এর বদলে)।
//! - শর্তের চারপাশে অপ্রয়োজনীয় parenthesis `(...)` না দেওয়া idiomatic Rust style।
//!
//! ## Core Concepts:
//! - Condition অবশ্যই `bool` টাইপের হতে হবে।
//! - Guard clauses / Early return ব্যবহার করে code-এর nesting কমানো যায়।
//! - `if` ছাড়া `else` থাকলে সেটি `()` (unit type) রিটার্ন করে।

/// Guard clause pattern ব্যবহার করে ইনপুট validate ও classify করে।
pub fn classify_latency_ms(ms: u32) -> &'static str {
    // Early return pattern: অপ্রয়োজনীয় else block এড়ায় এবং readability বাড়ায়
    if ms == 0 {
        return "Instant (Cache Hit)";
    }
    if ms < 50 {
        return "Fast";
    }
    if ms < 200 {
        return "Acceptable";
    }
    "Slow (Needs Investigation)"
}

/// Inline `if` expression ব্যবহার করে absolute value বের করে।
pub fn custom_abs(n: i32) -> i32 {
    // Rust-এ ternary operator (`? :`) নেই; `if ... else ...` সেই কাজ করে
    if n < 0 { -n } else { n }
}

fn main() {
    let latency = 35;

    // Idiomatic Rust-এ `if (latency < 50)` এভাবে parenthesis দেওয়া হয় না
    if latency < 50 {
        println!("API latency ({} ms) SLA-এর মধ্যে আছে।", latency);
    }

    // Multiple conditions combined
    let is_prod = true;
    let error_rate = 0.08;
    if is_prod && error_rate > 0.05 {
        println!("ALERT: Production error rate থ্রেশহোল্ড অতিক্রম করেছে!");
    }

    println!("Latency class: {}", classify_latency_ms(latency));
    println!("abs(-42) = {}", custom_abs(-42));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_latency() {
        assert_eq!(classify_latency_ms(0), "Instant (Cache Hit)");
        assert_eq!(classify_latency_ms(20), "Fast");
        assert_eq!(classify_latency_ms(120), "Acceptable");
        assert_eq!(classify_latency_ms(500), "Slow (Needs Investigation)");
    }

    #[test]
    fn test_custom_abs() {
        assert_eq!(custom_abs(-15), 15);
        assert_eq!(custom_abs(15), 15);
        assert_eq!(custom_abs(0), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Condition Must Be `bool`: `if x` (যেখানে `x` একটি integer বা Option) কাজ করবে না।
//    লিখতে হবে `if x != 0` অথবা `if x.is_some()`।
// 2. Curly Braces Mandatory: সিঙ্গল লাইন হলেও Rust-এ `{}` বাধ্যতামূলক — যা Apple's
//    "goto fail" ধরনের dangling-else বা single-line bug সম্পূর্ণরূপে অসম্ভব করে তোলে।
// 3. Early Returns: Clean code ইন্টারভিউতে গভীর `if-else` nesting না করে early return
//    ব্যবহার করলে কোড অনেক পরিষ্কার দেখায়।
