//! # 009: Higher-Ranked Trait Bounds (HRTB — `for<'a>`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - এমন একটি closure বা trait নিতে চাইলে যা *যেকোনো* arbitrary lifetime `'a`-এর জন্য কাজ করবে
//!   (যেমন `serde::Deserialize<'de>` বা `Fn(&'a str) -> &'a str`), তখন সাধারণ `<'a>` কাজ করে না;
//!   **`for<'a>` (HRTB)** লিখতে হয়!

/// `F` এমন একটি closure যা কল করার মুহূর্তে তৈরি হওয়া *যেকোনো* local `&str` borrow করতে পারবে।
pub fn apply_to_local<F>(formatter: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let local_text = String::from("  faang_rust_engineer  ");
    formatter(&local_text).to_string()
}

/// Trait-এ HRTB bound-এর উদাহরণ
pub trait StrValidator {
    fn validate(&self, input: &str) -> bool;
}

pub fn check_all<V>(validator: &V, samples: &[String]) -> bool
where
    V: for<'a> Fn(&'a str) -> bool,
{
    samples.iter().all(|s| validator(s.as_str()))
}

fn main() {
    let trimmed = apply_to_local(|s| s.trim());
    println!("Trimmed via HRTB: '{}'", trimmed);

    let ok = check_all(&|s: &str| !s.is_empty(), &["a".into(), "b".into()]);
    println!("All non-empty? {}", ok);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hrtb_closure() {
        assert_eq!(apply_to_local(|s| s.trim()), "faang_rust_engineer");
        assert!(check_all(&|s| s.len() >= 2, &["hi".into(), "rust".into()]));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. পার্থক্য: `fn foo<'a, F: Fn(&'a str)>(f: F)` মানে *caller* একটি নির্দিষ্ট `'a` বেছে দেবে
//    (ফলে `foo`-এর ভেতরের local String-এ কল করা যাবে না!); কিন্তু `for<'a> Fn(&'a str)` মানে
//    `f` ফাংশনটির ভেতরের *যেকোনো* lifetime-এ চলতে বাধ্য!
