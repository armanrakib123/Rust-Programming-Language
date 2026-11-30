//! # `Borrow` ও `BorrowMut` Trait (`std::borrow::Borrow`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - `HashMap<String, V>`-এ lookup করার সময় নতুন `String` (heap allocation) তৈরি না করে
//!   সরাসরি `&str` দিয়ে `map.get("key")` কল করা যায় কীভাবে? উত্তর: `Borrow<Q>` Trait!
//! - `Borrow` কেবল syntax convenience নয়; এটি একটি semantic contract দেয় যে
//!   borrowed type এবং owned type-এর `Hash`, `Eq` ও `Ord` আচরণ সম্পূর্ণ অভিন্ন।
//!
//! Core Concepts:
//! - `HashMap::get<Q>(&self, k: &Q)`-এ constraint থাকে `K: Borrow<Q>, Q: Hash + Eq + ?Sized`।
//! - `String` implements `Borrow<str>`, `Vec<T>` implements `Borrow<[T]>`, এবং যেকোনো `T` implements `Borrow<T>`।
//! - `AsRef`-এর সাথে মূল পার্থক্য: `Borrow` requires consistent `Eq`/`Ord`/`Hash` semantics।
//!
//! Time & Space Complexity:
//! - Zero-allocation lookup: `O(1)` average lookup in `HashMap` কোনো extra heap `String` তৈরি না করেই!

use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// Custom Key struct: উদাহরণস্বরূপ Case-Insensitive বা Normalized User ID।
#[derive(Debug, Clone, Eq)]
pub struct UserKey {
    pub username: String,
}

impl PartialEq for UserKey {
    fn eq(&self, other: &Self) -> bool {
        self.username == other.username
    }
}

impl Hash for UserKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // লক্ষ্য করুন: `str::hash` এর সাথে হুবহু মিল থাকতে হবে!
        self.username.as_str().hash(state);
    }
}

/// `UserKey`-এর জন্য `Borrow<str>` implement করা হলো যাতে `&str` দিয়ে `HashMap` lookup করা যায়।
impl Borrow<str> for UserKey {
    fn borrow(&self) -> &str {
        &self.username
    }
}

/// Generic ফাংশন যা `Borrow<str>` গ্রহণ করে—অর্থাৎ `String`, `&str`, `Cow<str>` বা `UserKey` সবই কাজ করবে।
pub fn count_chars<S: Borrow<str>>(text: S) -> usize {
    text.borrow().chars().count()
}

fn main() {
    let mut permissions: HashMap<UserKey, &'static str> = HashMap::new();
    permissions.insert(
        UserKey {
            username: String::from("alice_admin"),
        },
        "READ_WRITE",
    );

    // কোনো নতুন `UserKey` বা `String` allocate না করেই `&str` দিয়ে lookup!
    let role = permissions.get("alice_admin");
    println!("Lookup with &str: {:?}", role);

    // Generic `Borrow<str>` ব্যবহার
    println!("Chars in String: {}", count_chars(String::from("Google")));
    println!("Chars in &str: {}", count_chars("Rust"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hashmap_zero_alloc_lookup() {
        let mut map = HashMap::new();
        map.insert(
            UserKey {
                username: String::from("bob"),
            },
            100,
        );
        assert_eq!(map.get("bob"), Some(&100));
        assert_eq!(map.get("charlie"), None);
    }

    #[test]
    fn test_borrow_generic_function() {
        let key = UserKey {
            username: String::from("sre_user"),
        };
        assert_eq!(count_chars(&key), 8);
        assert_eq!(count_chars(key), 8);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Critical Invariant Violation Bug: আপনি যদি `UserKey`-এ case-insensitive `Hash`/`Eq`
//    ব্যবহার করেন কিন্তু `Borrow<str>` রিটার্ন করেন মূল string (case-sensitive), তবে
//    `HashMap::get("ALICE")` নীরবে `None` রিটার্ন করবে! `Borrow`-এর Hash/Eq অবশ্যই borrowed type-এর সমান হতে হবে।
// 2. `Borrow<T>` vs `AsRef<T>`: HashMap/BTreeMap key lookup-এ `Borrow`, আর file path বা
//    byte buffer view-এর মতো cheap reference conversion-এ `AsRef` ব্যবহার করুন।
