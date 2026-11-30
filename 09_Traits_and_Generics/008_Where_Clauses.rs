//! # `where` Clauses - জটিল জেনেরিক কনস্ট্রেইন্টকে পঠনযোগ্য করার উপায়
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! একাধিক জেনেরিক প্যারামিটার (`T`, `U`, `K`, `V`, `E`) এবং তাদের ওপর লম্বা লম্বা Trait Bounds থাকলে
//! ফাংশনের সিগনেচার এক লাইনে পড়ার অযোগ্য হয়ে যায়। **`where` ক্লজ** প্যারামিটার ও রিটার্ন টাইপকে
//! পরিষ্কার রাখে এবং এমন কিছু **Expressive Bounds** লিখতে দেয় যা ইনলাইন `<T: ...>` দিয়ে
//! লেখাই সম্ভব নয় (যেমন Associated Types বা Non-type parameter bounds)!
//!
//! ## Core Concepts:
//! 1. **Readability**: ফাংশন নাম, ইনপুট ও আউটপুট এক নজরে দেখা যায়, বাউন্ডগুলো নিচে থাকে।
//! 2. **Bounds on Concrete/Associated Types**: `where Option<T>: Debug`, `where I::Item: Ord` —
//!    যা ইনলাইন সিনট্যাক্সে লেখা যায় না!
//! 3. **Higher-Ranked Trait Bounds (HRTB)**: `where F: for<'a> Fn(&'a str) -> bool`।

use std::fmt::{Debug, Display};
use std::iter::Sum;

/// `where` ক্লজ ব্যবহার করে পরিচ্ছন্ন ফাংশন সিগনেচার:
/// কলার ফাংশনের নাম ও রিটার্ন টাইপ (`Result<String, E>`) এক নজরেই পড়তে পারে।
fn merge_and_format<K, V, E>(
    key: K,
    val_result: Result<V, E>,
) -> Result<String, E>
where
    K: Display + Debug,
    V: Display + Clone,
    E: std::error::Error,
{
    let v = val_result?;
    Ok(format!("Key({:?} / {}) => Value({})", key, key, v))
}

/// এমন একটি বাউন্ড যা কেবল `where` ক্লজেই লেখা সম্ভব:
/// এখানে ইটারেটর `I`-এর অ্যাসোসিয়েটেড টাইপ `I::Item`-এর ওপর বাউন্ড দেওয়া হয়েছে!
fn sum_and_max<I>(iter: I) -> Option<(I::Item, I::Item)>
where
    I: Iterator,
    I::Item: Copy + Ord + Sum<I::Item>,
{
    let items: Vec<I::Item> = iter.collect();
    if items.is_empty() {
        return None;
    }
    let max_val = *items.iter().max()?;
    let total: I::Item = items.into_iter().sum();
    Some((total, max_val))
}

/// Higher-Ranked Trait Bound (HRTB) `for<'a>`-এর উদাহরণ:
/// ক্লোজারটি যেকোনো স্বল্পস্থায়ী লাইফটাইম `'a`-এর `&'a str` গ্রহণ করতে পারবে।
fn filter_logs<'data, F>(logs: &'data [&'data str], predicate: F) -> Vec<&'data str>
where
    F: Fn(&str) -> bool, // এটি মূলত `for<'a> Fn(&'a str) -> bool`-এর সংক্ষিপ্ত রূপ
{
    logs.iter().copied().filter(|&line| predicate(line)).collect()
}

/// স্ট্রাক্ট এবং `impl` ব্লকেও `where` ক্লজ
struct ReportGenerator<T> {
    data: T,
}

impl<T> ReportGenerator<T>
where
    T: Debug + PartialEq,
{
    fn is_matching(&self, other: &T) -> bool {
        &self.data == other
    }

    fn render(&self) -> String {
        format!("REPORT: {:?}", self.data)
    }
}

fn main() {
    println!("=== where Clauses ডেমো ===");

    // ১. merge_and_format
    let ok_res: Result<i32, std::io::Error> = Ok(200);
    println!("{:?}", merge_and_format("status", ok_res));

    // ২. Associated Type Bound (sum_and_max)
    let nums = vec![10, 45, 25, 20];
    println!("যোগফল ও সর্বোচ্চ: {:?}", sum_and_max(nums.into_iter()));
    println!("খালি ভেক্টর: {:?}", sum_and_max(std::iter::empty::<i32>()));

    // ৩. HRTB লগ ফিল্টার
    let logs = ["INFO ok", "ERROR disk full", "WARN latency", "ERROR timeout"];
    let errors = filter_logs(&logs, |line| line.starts_with("ERROR"));
    println!("ফিল্টার করা এরর লগ: {:?}", errors);

    // ৪. Struct impl with where
    let gen = ReportGenerator { data: vec![1, 2, 3] };
    println!("{} | Match? {}", gen.render(), gen.is_matching(&vec![1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_and_max() {
        assert_eq!(sum_and_max([3, 7, 2].into_iter()), Some((12, 7)));
        assert_eq!(sum_and_max(std::iter::empty::<i32>()), None);
    }

    #[test]
    fn test_filter_logs() {
        let data = ["ERROR 1", "INFO 2", "ERROR 3"];
        assert_eq!(filter_logs(&data, |s| s.contains("ERROR")), vec!["ERROR 1", "ERROR 3"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust কোডে ২টির বেশি Trait Bound বা ১টির বেশি Type Parameter থাকলে সর্বদা `where` ক্লজ
//    ব্যবহার করা idiomatic (rustfmt ও Clippy-সমর্থিত স্টাইল)।
// ২. `where` ক্লজ কেবল টাইপ প্যারামিটারেই নয়, যেকোনো arbitrary টাইপের ওপর শর্ত দিতে পারে,
//    যেমন: `where Vec<T>: Clone` বা `where <T as Iterator>::Item: Display`।
// ৩. ইন্টারভিউতে `for<'a>` (HRTB) কেন লাগে জিজ্ঞাসা করলে বলুন: যখন একটি ক্লোজার বা ফাংশন এমন
//    রেফারেন্সের ওপর কাজ করে যার লাইফটাইম ফাংশনের ভেতরেই তৈরি ও শেষ হয় (বাইরের `'a` নয়)।
