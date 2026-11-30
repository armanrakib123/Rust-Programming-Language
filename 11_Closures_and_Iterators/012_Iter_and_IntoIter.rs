//! # `.iter()`, `.iter_mut()`, এবং `.into_iter()`-এর পার্থক্য
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust ইন্টারভিউ এবং কোড রিভিউয়ের সবচেয়ে কমন প্রশ্নগুলোর একটি:
//!   `iter()`, `iter_mut()`, এবং `into_iter()`-এর মধ্যে ownership ও item type-এর পার্থক্য কী?
//! - ভুল method ব্যবহার করলে অপ্রয়োজনীয় `.clone()` করতে হয় অথবা collection move হয়ে compile error আসে!
//!
//! Core Concepts:
//! 1. `collection.iter()` -> `Item = &T` (Shared immutable borrow; collection অক্ষত থাকে)।
//! 2. `collection.iter_mut()` -> `Item = &mut T` (Exclusive mutable borrow; in-place পরিবর্তন সম্ভব)।
//! 3. `collection.into_iter()` -> `Item = T` (Ownership move করে; collection ধ্বংস/consume হয়)।
//!    বিশেষ দ্রষ্টব্য: `(&collection).into_iter()` মানে `iter()`, এবং `(&mut collection).into_iter()` মানে `iter_mut()`!
//!
//! Time & Space Complexity:
//! - তিনটিই `O(1)` initialization এবং `O(N)` traversal; কোনো heap allocation নেই।

/// ১. `iter()` (&T): শুধুমাত্র পড়া (Read-only inspection)
pub fn count_active_services(services: &[String]) -> usize {
    services.iter().filter(|name| !name.starts_with("deprecated_")).count()
}

/// ২. `iter_mut()` (&mut T): কোনো নতুন `Vec` না বানিয়েই in-place আপডেট (Zero-allocation)
pub fn normalize_service_names(services: &mut [String]) {
    for name in services.iter_mut() {
        *name = name.trim().to_ascii_lowercase();
    }
}

/// ৩. `into_iter()` (T): Ownership transfer করে নতুন structure-এ রূপান্তর (Zero-copy move!)
pub fn move_into_tagged_tuples(services: Vec<String>) -> Vec<(usize, String)> {
    services
        .into_iter()
        .enumerate()
        // এখানে `s` হলো owned `String`; তাই কোনো `.clone()` ছাড়াই tuple-এ move হলো!
        .map(|(idx, s)| (idx + 1, s))
        .collect()
}

fn main() {
    let mut services = vec![
        String::from("  Auth-Svc "),
        String::from("deprecated_Legacy"),
        String::from(" Billing-Svc"),
    ];

    // Read-only borrow
    println!("Active count before normalize: {}", count_active_services(&services));

    // In-place mutation
    normalize_service_names(&mut services);
    println!("After normalize: {:?}", services);

    // Ownership move
    let tagged = move_into_tagged_tuples(services);
    println!("Tagged (ownership moved): {:?}", tagged);
    // এখানে `services` আর ব্যবহার করা যাবে না কারণ `into_iter()` এটিকে consume করেছে!
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iter_mut_and_into_iter() {
        let mut items = vec![String::from(" API "), String::from("DB")];
        normalize_service_names(&mut items);
        assert_eq!(items, vec!["api", "db"]);

        let active = count_active_services(&items);
        assert_eq!(active, 2);

        let moved = move_into_tagged_tuples(items);
        assert_eq!(moved, vec![(1, String::from("api")), (2, String::from("db"))]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Copy Type Trap: `Vec<i32>`-এর উপর `.iter()` চালালে item type হয় `&i32`, কিন্তু
//    `into_iter()` চালালে হয় `i32`। অনেক সময় `.copied()` (যেমন `vec.iter().copied()`) ব্যবহার
//    করে মূল `Vec` অক্ষত রেখেই `i32` পাওয়া যায়!
// 2. String Slice Pitfall: `vec_of_strings.into_iter()` চালালে `String` move হয়, যা
//    `.clone()` করার চেয়ে অনেক দ্রুত যখন মূল `Vec` আর দরকার নেই।
