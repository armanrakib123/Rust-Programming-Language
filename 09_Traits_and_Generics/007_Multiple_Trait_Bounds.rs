//! # Multiple Trait Bounds - `+` সিনট্যাক্স দিয়ে একাধিক সক্ষমতার সমন্বয়
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! বাস্তব জগতের অ্যালগরিদমে একটি জেনেরিক টাইপের ওপর একসাথে একাধিক শর্ত থাকে:
//! যেমন একটি HashMap Key অবশ্যই `Eq + Hash` হতে হবে; একটি Concurrent Cache-এর ভ্যালু
//! অবশ্যই `Clone + Send + Sync + 'static` হতে হবে; বা একটি Sortable Entity অবশ্যই
//! `Ord + Debug + Clone` হতে হবে। `+` অপারেটর দিয়ে আমরা ঠিক প্রয়োজনীয় সংযোগ তৈরি করি।
//!
//! ## Core Concepts:
//! 1. **Inline `+` Syntax**: `T: Hash + Eq + Debug`।
//! 2. **Lifetime + Trait Bounds**: `T: Send + Sync + 'static` (থ্রেড ও Async-এ অপরিহার্য)।
//! 3. **Trait Alias Workaround**: Rust stable-এ সরাসরি `trait Alias = A + B` না থাকায়,
//!    সুপারট্রেইট + ব্ল্যাঙ্কেট ইমপ্লিমেন্টেশন দিয়ে **Trait Bundle** তৈরি করা!

use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

/// Trait Bundle Pattern (Stable Rust-এ Trait Alias-এর বিকল্প):
/// যেকোনো টাইপ যা `Eq + Hash + Clone + Debug` ইমপ্লিমেন্ট করে, সে স্বয়ংক্রিয়ভাবে `CacheKey` হবে!
pub trait CacheKey: Eq + Hash + Clone + Debug {}
impl<T: Eq + Hash + Clone + Debug> CacheKey for T {}

/// Multiple Trait Bounds ব্যবহার করে একটি জেনেরিক ফ্রিকোয়েন্সি কাউন্টার।
/// Time Complexity: O(N), Space Complexity: O(K) যেখানে K = ইউনিক আইটেম সংখ্যা।
fn count_frequencies<T: Eq + Hash + Clone>(items: &[T]) -> HashMap<T, usize> {
    let mut freq = HashMap::with_capacity(items.len());
    for item in items {
        *freq.entry(item.clone()).or_insert(0) += 1;
    }
    freq
}

/// একাধিক বাউন্ড ও `'static` লাইফটাইম বাউন্ডসহ কনকারেন্ট-রেডি মেসেজ ডিসপ্যাচার।
fn dispatch_to_worker<T: Debug + Send + Sync + 'static>(payload: T) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        format!("ওয়ার্কার থ্রেডে প্রসেস হয়েছে: {:?}", payload)
    })
}

/// আমাদের কাস্টম `CacheKey` বান্ডেল ট্রেইট ব্যবহার করে পরিচ্ছন্ন ফাংশন সিগনেচার।
fn lookup_or_insert<K: CacheKey, V: Clone + Debug>(
    map: &mut HashMap<K, V>,
    key: K,
    default_val: V,
) -> V {
    if let Some(existing) = map.get(&key) {
        println!("Cache HIT for {:?}", key);
        existing.clone()
    } else {
        println!("Cache MISS for {:?} -> Inserting {:?}", key, default_val);
        map.insert(key, default_val.clone());
        default_val
    }
}

fn main() {
    println!("=== Multiple Trait Bounds & Trait Bundle ডেমো ===");

    // ১. ফ্রিকোয়েন্সি কাউন্টার
    let tags = ["rust", "systems", "rust", "faang", "systems", "rust"];
    let counts = count_frequencies(&tags);
    println!("ট্যাগ ফ্রিকোয়েন্সি: {:?}", counts);

    // ২. CacheKey বান্ডেল ব্যবহার
    let mut cache: HashMap<String, i32> = HashMap::new();
    lookup_or_insert(&mut cache, "shard_01".into(), 100);
    lookup_or_insert(&mut cache, "shard_01".into(), 999);

    // ৩. Send + Sync + 'static সহ থ্রেডে পাঠানো
    let handle = dispatch_to_worker(vec![1, 2, 3]);
    println!("{}", handle.join().unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_frequencies() {
        let nums = [1, 2, 2, 3, 3, 3];
        let map = count_frequencies(&nums);
        assert_eq!(map.get(&1), Some(&1));
        assert_eq!(map.get(&2), Some(&2));
        assert_eq!(map.get(&3), Some(&3));
    }

    #[test]
    fn test_cache_key_bundle() {
        let mut map = HashMap::new();
        assert_eq!(lookup_or_insert(&mut map, 42u64, "init"), "init");
        assert_eq!(lookup_or_insert(&mut map, 42u64, "override"), "init");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ `Hash` ট্রেইট থাকলে সাধারণত `Eq`-ও থাকতে হয়; আর `Eq` করতে হলে `PartialEq` থাকতে হয়।
// ২. `Send + Sync + 'static` মানে এই নয় যে ডেটা চিরকাল বেঁচে থাকবে (`'static` reference নয়!);
//    এর অর্থ হলো টাইপটির ভেতরে কোনো নন-স্ট্যাটিক (অস্থায়ী) রেফারেন্স ধার করা নেই, তাই এটি
//    যেকোনো থ্রেডে মালিকানা নিয়ে যেতে নিরাপদ।
// ৩. ভবিষ্যতের কোড পরিচ্ছন্ন রাখতে বড় বড় বাউন্ড (`Eq + Hash + Clone + Debug`) বারবার না লিখে
//    উপরের মতো `trait CacheKey: ...` + Blanket Impl প্যাটার্ন ব্যবহার করুন।
