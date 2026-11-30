//! # `map` ও `filter` Deep Dive (ম্যাপ, ফিল্টার ও ডেটা ট্রান্সফর্মেশন)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Functional data pipelines-এর দুটি প্রধান স্তম্ভ হলো `map` (1-to-1 transformation)
//!   এবং `filter` (predicate-based selection)।
//! - Rust-এ `filter`-এর closure-এ double reference (`&&T`) কীভাবে আসে এবং কখন `.copied()`
//!   বা pattern destructuring (`|&&x|`) ব্যবহার করতে হয়—তা প্রায়ই ডেভেলপারদের বিভ্রান্ত করে।
//!
//! Core Concepts:
//! - `iter.filter(predicate)`-এ predicate পায় `&Self::Item`!
//!   তাই `slice.iter()` এর `Item = &i32` হলে `filter` পায় `&&i32`!
//! - `map` closure পায় `Self::Item` by value (অর্থাৎ `slice.iter()` হলে `&i32`)।
//! - `filter().map()` vs `map().filter()`: আগে `filter` করলে অপ্রয়োজনীয় item-এর উপর
//!   expensive `map` অপারেশন চালানো থেকে বাঁচা যায় (Performance Optimization!)।
//!
//! Time & Space Complexity:
//! - `O(N)` single-pass fused loop (compiler `filter` ও `map`-কে একটিই লুপে fuse করে)।

#[derive(Debug, Clone, PartialEq)]
pub struct ApiMetric {
    pub endpoint: String,
    pub latency_ms: u32,
    pub status: u16,
}

/// প্রোডাকশন লগ ফিল্টারিং: কেবল 5xx server error গুলোর endpoint ও latency বের করে
/// `filter` আগে করায় 2xx/4xx রিকোয়েস্টগুলোর জন্য কোনো `String` formatting হয় না!
pub fn format_slow_server_errors(metrics: &[ApiMetric], threshold_ms: u32) -> Vec<String> {
    metrics
        .iter()
        // `m` এর type হলো `&ApiMetric`
        .filter(|m| m.status >= 500 && m.latency_ms >= threshold_ms)
        // কেবল ফিল্টার পাস করা item-গুলোর জন্যই `format!` heap allocation হবে!
        .map(|m| format!("{} -> {}ms ({})", m.endpoint, m.latency_ms, m.status))
        .collect()
}

/// `&&i32` destructuring বনাম `.copied()`-এর পরিচ্ছন্ন তুলনা
pub fn sum_even_squares(nums: &[i32]) -> i32 {
    nums.iter()
        .copied() // `&i32` -> `i32` বানিয়ে দেয়
        .filter(|&x| x % 2 == 0) // এখন শুধু `&i32`, তাই `|&x|` পরিষ্কার!
        .map(|x| x * x)
        .sum()
}

fn main() {
    let metrics = vec![
        ApiMetric { endpoint: String::from("/health"), latency_ms: 2, status: 200 },
        ApiMetric { endpoint: String::from("/checkout"), latency_ms: 850, status: 503 },
        ApiMetric { endpoint: String::from("/search"), latency_ms: 40, status: 500 },
    ];

    let alerts = format_slow_server_errors(&metrics, 100);
    println!("Slow 5xx alerts: {:?}", alerts);

    println!("Sum of even squares [1..=5]: {}", sum_even_squares(&[1, 2, 3, 4, 5]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_before_map_selectivity() {
        let data = vec![
            ApiMetric { endpoint: String::from("/a"), latency_ms: 500, status: 200 },
            ApiMetric { endpoint: String::from("/b"), latency_ms: 500, status: 502 },
            ApiMetric { endpoint: String::from("/c"), latency_ms: 50, status: 500 },
        ];
        assert_eq!(
            format_slow_server_errors(&data, 200),
            vec![String::from("/b -> 500ms (502)")]
        );
    }

    #[test]
    fn test_sum_even_squares() {
        assert_eq!(sum_even_squares(&[1, 2, 3, 4]), 20); // 4 + 16
        assert_eq!(sum_even_squares(&[1, 3, 5]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Order Matters (`filter` before `map`): সবসময় cheap `filter` আগে ও expensive `map`
//    (যেমন JSON parsing বা String formatting) পরে রাখুন।
// 2. Side Effects in `map` Anti-pattern: `vec.iter().map(|x| println!("{}", x))` কিছুই
//    প্রিন্ট করবে না (কারণ `map` lazy!), আর side-effect-এর জন্য `.for_each(...)` বা `for`
//    loop ব্যবহার করুন; `.inspect(...)` কেবল debugging-এর জন্য।
