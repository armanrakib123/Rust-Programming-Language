//! # 015: `HashMap` Operations (`entry` API, Frequency Count, Grouping, Retain)
//!
//! এই ফাইলে `HashMap`-এর সবচেয়ে শক্তিশালী **Entry API** (`entry`, `or_insert`, `or_insert_with`, `and_modify`) আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `if map.contains_key(&k) { ... } else { map.insert(k, v); }` করলে Hash computation **দুইবার** হয়!
//! - `map.entry(k)` ব্যবহার করলে মাত্র **একবার** hash করে lookup + insert/update সম্পন্ন হয় (Single lookup)!
//!
//! ## Core Concepts:
//! - `or_insert(default)`: Key না থাকলে default বসায় এবং `&mut V` দেয়।
//! - `or_insert_with(|| expensive())`: Lazy evaluation—key থাকলে closure-টি call-ই হয় না!
//! - `and_modify(|v| *v += 1).or_insert(1)`: প্রচলিত update-or-insert প্যাটার্ন।

use std::collections::HashMap;

/// Word Frequency Counter (Single hash lookup per word)
pub fn count_word_frequencies<'a>(text: &'a str) -> HashMap<&'a str, usize> {
    let mut freq = HashMap::new();
    for word in text.split_whitespace() {
        // entry API দিয়ে একবার lookup-এই count বাড়ানো
        *freq.entry(word).or_insert(0) += 1;
    }
    freq
}

/// Group Anagrams (Classic Google/Meta Interview Problem)
/// Time: O(N * K log K), যেখানে K হলো শব্দের গড় দৈর্ঘ্য
pub fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::with_capacity(words.len());

    for word in words {
        let mut chars: Vec<char> = word.chars().collect();
        chars.sort_unstable();
        let canonical_key: String = chars.into_iter().collect();

        // or_insert_with দিয়ে শুধুমাত্র নতুন key হলেই Vec::new() তৈরি হবে
        groups.entry(canonical_key).or_insert_with(Vec::new).push(word);
    }

    groups.into_values().collect()
}

fn main() {
    // ১. Frequency Counting
    let text = "rust is fast and rust is safe and fast";
    let counts = count_word_frequencies(text);
    println!("Word frequencies: {:?}", counts);

    // ২. `and_modify` + `or_insert`
    let mut cache_hits: HashMap<&str, u32> = HashMap::new();
    for endpoint in ["/home", "/api", "/home", "/home"] {
        cache_hits
            .entry(endpoint)
            .and_modify(|hits| *hits += 1)
            .or_insert(1);
    }
    println!("Endpoint hits: {:?}", cache_hits);

    // ৩. `retain` দিয়ে শর্তসাপেক্ষে filter করা (যাদের hit < 2 তাদের বাদ দাও)
    cache_hits.retain(|_, &mut hits| hits >= 2);
    println!("Popular endpoints (>=2): {:?}", cache_hits);

    // ৪. Group Anagrams ডেমো
    let input = vec![
        "eat".into(), "tea".into(), "tan".into(),
        "ate".into(), "nat".into(), "bat".into(),
    ];
    println!("Anagram groups: {:?}", group_anagrams(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_frequencies() {
        let counts = count_word_frequencies("a b a c a b");
        assert_eq!(counts.get("a"), Some(&3));
        assert_eq!(counts.get("b"), Some(&2));
        assert_eq!(counts.get("c"), Some(&1));
    }

    #[test]
    fn test_group_anagrams() {
        let input = vec!["ab".into(), "ba".into(), "cd".into()];
        let mut groups = group_anagrams(input);
        for g in &mut groups {
            g.sort();
        }
        groups.sort_by_key(|g| g.len());
        assert_eq!(groups, vec![vec!["cd".to_string()], vec!["ab".to_string(), "ba".to_string()]]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `map.entry(key)` ownership নেয় `key`-এর! তাই যদি `key` হয় `String` এবং সেটি ইতিমধ্যেই map-এ থাকে,
//    তবে অযথা `.to_string()` করে `entry` call করলে unnecessary allocation হয়।
//    সেক্ষেত্রে `if let Some(v) = map.get_mut(key_str)` চেক করে তারপর না পেলে `insert(key_str.to_owned(), ...)` করা ভালো।
// 2. `or_default()` ব্যবহার করা যায় যদি Value type `Default` implement করে (যেমন `Vec`, `usize`, `i32`)।
// 3. `into_keys()` এবং `into_values()` (Rust 1.54+) দিয়ে map consume করে keys/values নেওয়া যায়।
