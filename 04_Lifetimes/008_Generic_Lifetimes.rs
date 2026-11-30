//! # 008: Generic Lifetimes (জেনেরিক টাইপ ও লাইফটাইমের সমন্বয়)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! বাস্তব Rust কোডে কেবল `'a` নয়, বরং `Generic Type <T>`, `Trait Bounds`, এবং `Lifetimes <'a>`
//! একসাথে কাজ করে (যেমন `CacheEntry<'a, K, V>` বা `Response<'a, T>`)।
//! Parameter-এর ক্রম (Order: lifetimes আগে, তারপর types, তারপর const generics) জানা থাকা আবশ্যক।
//!
//! ## Core Concepts:
//! - Generic parameter order: `<'a, 'b, T, U, const N: usize>`।
//! - একই সাথে lifetime `'a`, type `T`, এবং `where` clause ব্যবহার করে অত্যন্ত flexible API ডিজাইন করা যায়।

use std::fmt::Display;

/// একটি generic wrapper যা একটি borrowed value এবং একটি owned metadata রাখে।
#[derive(Debug)]
struct TaggedSlice<'a, T> {
    tag: &'a str,
    data: &'a [T],
}

impl<'a, T: PartialEq> TaggedSlice<'a, T> {
    fn new(tag: &'a str, data: &'a [T]) -> Self {
        Self { tag, data }
    }

    fn contains(&self, target: &T) -> bool {
        self.data.contains(target)
    }
}

/// Lifetime, Type Parameter `T`, এবং Trait Bound একসাথে একই ফাংশনে।
/// এটি আগে একটি announcement print করে এবং তারপর দুটি slice-এর মধ্যে বড়টি ফেরত দেয়।
fn longest_with_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("Announcement! {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

/// Generic Key-Value Lookup: slice of tuples থেকে key ম্যাচ করে reference ফেরত দেয়।
/// Time Complexity: O(N), Space Complexity: O(1)
fn find_in_pairs<'a, K, V>(pairs: &'a [(K, V)], target: &K) -> Option<&'a V>
where
    K: PartialEq,
{
    for (k, v) in pairs {
        if k == target {
            return Some(v);
        }
    }
    None
}

fn main() {
    println!("=== 008: Generic Lifetimes ===");
    let nums = [10, 20, 30, 40];
    let tagged = TaggedSlice::new("metrics", &nums);
    println!("Tag: {}, contains 30? {}", tagged.tag, tagged.contains(&30));

    let winner = longest_with_announcement("Kubernetes", "Docker", "Comparing orchestrators");
    println!("Winner: {}", winner);

    let env_vars = [("ENV", "production"), ("REGION", "asia-south1")];
    println!("Lookup REGION: {:?}", find_in_pairs(&env_vars, &"REGION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tagged_slice() {
        let items = ["a", "b", "c"];
        let ts = TaggedSlice::new("letters", &items);
        assert!(ts.contains(&"b"));
        assert!(!ts.contains(&"z"));
    }

    #[test]
    fn test_longest_with_announcement() {
        assert_eq!(longest_with_announcement("ab", "abcd", 101), "abcd");
    }

    #[test]
    fn test_find_in_pairs() {
        let pairs = [(1, "one"), (2, "two")];
        assert_eq!(find_in_pairs(&pairs, &2), Some(&"two"));
        assert_eq!(find_in_pairs(&pairs, &9), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Syntax Rule: Rust-এ সর্বদা lifetime parameters (`'a, 'b`) type parameters (`T, U`)-এর আগে লিখতে হয়।
//    `fn foo<T, 'a>()` লিখলে syntax error হবে!
// 2. এখানে `find_in_pairs` ফাংশনে `target: &K`-এর lifetime `'a` নয়; কারণ আমরা `target` ফেরত দিচ্ছি না।
//    তাই `target` অস্থায়ী হলেও সমস্যা নেই।
// 3. `where` clause ব্যবহার করলে বড় generic signature পড়া অনেক সহজ হয় (clean code practice)।
