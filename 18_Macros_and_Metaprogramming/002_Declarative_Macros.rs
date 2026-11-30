//! # 002: Declarative Macros (`macro_rules!` Pattern Matching)
//!
//! ## Core Concepts:
//! - Declarative macros compile-time-এ token tree-র ওপর pattern matching (`match`-এর মতো)
//!   করে এক কোডকে অন্য কোডে expand করে।
//! - `#[macro_export]` দিলে ম্যাক্রোটি crate-এর root থেকে বাইরের মডিউলে ব্যবহার করা যায়।

/// `HashMap` সহজে বানানোর জন্য `map!` ম্যাক্রো (Python dict literal-এর মতো!)
macro_rules! map {
    ( $( $key:expr => $val:expr ),* $(,)? ) => {{
        let mut m = std::collections::HashMap::new();
        $(
            m.insert($key, $val);
        )*
        m
    }};
}

fn main() {
    let scores = map! {
        "Google" => 100,
        "Meta" => 95,
        "Amazon" => 90,
    };
    println!("Scores map: {:?}", scores);
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_map_macro() {
        let m = map! { "a" => 1, "b" => 2 };
        assert_eq!(m.get("a"), Some(&1));
        assert_eq!(m.get("b"), Some(&2));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Trailing comma (`$(,)?`) সাপোর্ট দেওয়া ভালো API ergonomic অভ্যাস।
// 2. `{{ ... }}` ডাবল curly brace ব্যবহার করে block expression তৈরি করা হয় যাতে ভেতরের
//    `let mut m` বাইরের scope-এ leak না হয়!
