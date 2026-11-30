//! # 011: Lifetimes and Borrowing (লাইফটাইম ও বরোয়িংয়ের আন্তঃসম্পর্ক)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Borrow Checker-এর দুটি মূল নিয়ম (Aliasing XOR Mutability) সবসময় lifetime-এর মাধ্যমেই
//! enforced হয়। বিশেষ করে struct-এর ভিন্ন ভিন্ন field-এ split borrowing, reborrowing, এবং
//! loop-এর ভেতরে mutable borrow করার সময় lifetime কীভাবে কাজ করে তা না জানলে জটিল
//! compile error-এ আটকে যেতে হয়।
//!
//! ## Core Concepts:
//! - **Split Borrowing**: Rust একটি struct-এর ভিন্ন ভিন্ন field-এ একই সময়ে আলাদা mutable borrow
//!   অনুমোদন করে (কারণ field-গুলো disjoint memory)।
//! - **Slice Splitting (`split_at_mut`)**: একটি `&mut [T]`-কে দুটি disjoint `&mut [T]`-তে ভাগ করে।
//! - **Reborrowing**: `&mut T` যখন ফাংশনে যায়, তখন তা move না হয়ে স্বয়ংক্রিয়ভাবে reborrow হয়।

struct Metrics {
    requests: u64,
    errors: u64,
}

/// Split Borrowing-এর উদাহরণ: দুটি field-কে একই সময়ে আলাদাভাবে mutate করা হচ্ছে।
fn update_both_fields(m: &mut Metrics) {
    let req_ref = &mut m.requests; // কেবল `requests` field-এর borrow
    let err_ref = &mut m.errors;   // কেবল `errors` field-এর borrow (disjoint!)
    *req_ref += 10;
    *err_ref += 1;
}

/// Reborrowing-এর উদাহরণ: `r: &mut i32` Copy নয়, তবুও পরপর ফাংশনে পাস করা যায়
/// কারণ compiler `&mut *r` আকারে অস্থায়ী reborrow তৈরি করে।
fn increment(val: &mut i32) {
    *val += 1;
}

/// Disjoint mutable slice borrow (`split_at_mut`)—Merge Sort বা Parallel Partitioning-এ অপরিহার্য।
fn swap_halves_first_elements(slice: &mut [i32]) {
    let mid = slice.len() / 2;
    if mid == 0 {
        return;
    }
    let (left, right) = slice.split_at_mut(mid);
    std::mem::swap(&mut left[0], &mut right[0]);
}

fn main() {
    println!("=== 011: Lifetime and Borrowing ===");
    let mut metrics = Metrics {
        requests: 100,
        errors: 2,
    };
    update_both_fields(&mut metrics);
    println!("Requests: {}, Errors: {}", metrics.requests, metrics.errors);

    let mut count = 0;
    let count_ref = &mut count;
    increment(count_ref); // Reborrow #1
    increment(count_ref); // Reborrow #2 (`count_ref` এখনো alive!)
    println!("Count after reborrows: {}", count_ref);

    let mut arr = [1, 2, 10, 20];
    swap_halves_first_elements(&mut arr);
    println!("After split_at_mut swap: {:?}", arr);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_borrowing() {
        let mut m = Metrics { requests: 0, errors: 0 };
        update_both_fields(&mut m);
        assert_eq!(m.requests, 10);
        assert_eq!(m.errors, 1);
    }

    #[test]
    fn test_reborrowing() {
        let mut x = 5;
        let r = &mut x;
        increment(r);
        increment(r);
        assert_eq!(*r, 7);
    }

    #[test]
    fn test_split_at_mut() {
        let mut data = [1, 2, 3, 4];
        swap_halves_first_elements(&mut data);
        assert_eq!(data, [3, 2, 1, 4]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Common Pitfall: যদি আপনি `m.get_req_mut()` এবং `m.get_err_mut()` নামে দুটি method লিখেন,
//    তবে একসাথে দুটি কল করা যাবে না! কারণ method signature পুরো `&mut self`-কে lock করে ফেলে,
//    কিন্তু সরাসরি field access (`&mut m.requests`, `&mut m.errors`) করলে compiler disjointness বোঝে।
// 2. Polonius (Next-gen borrow checker) এবং NLL: কিছু conditional early-return borrow pattern
//    (যেমন `HashMap::get` করে `None` হলে `insert` করা) NLL-এ এখনো error দিতে পারে; সেক্ষেত্রে
//    `map.entry(key).or_insert(...)` ব্যবহার করাই idiomatic সমাধান।
