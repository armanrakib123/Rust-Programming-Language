//! # Topic: Borrowing Rules & NLL (বরোয়িং-এর নিয়মাবলি ও Non-Lexical Lifetimes)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - "Aliasing XOR Mutability" — এটি Rust-এর নিরাপত্তা মডেলের হৃদপিণ্ড।
//! - Non-Lexical Lifetimes (NLL, Rust 2018+) কীভাবে কাজ করে তা না জানলে আপনি
//!   বাস্তব প্রজেক্টে Borrow Checker-এর error সমাধান করতে পারবেন না।
//!
//! ## Core Concepts (The 2 Rules of Borrowing):
//! 1. যেকোনো সময় হয় **অসংখ্য Immutable Reference (`&T`)** থাকতে পারবে, **অথবা** কেবল
//!    **একটিমাত্র Mutable Reference (`&mut T`)** থাকতে পারবে — কিন্তু দুটো একসাথে নয়!
//! 2. প্রতিটি Reference অবশ্যই **Valid** হতে হবে (কখনোই dangling হতে পারবে না)।
//! - **NLL (Non-Lexical Lifetimes)**: একটি reference-এর lifetime তার lexical `{}` scope-এর
//!   শেষ পর্যন্ত নয়, বরং **সর্বশেষ যে লাইনে সেটি ব্যবহৃত হয়েছে (last use)** ঠিক সেখানেই শেষ হয়!

/// NLL কীভাবে একই scope-এ read এবং write উভয়ই নিরাপদভাবে করতে দেয় তার উদাহরণ।
pub fn nll_demo(data: &mut Vec<i32>) -> usize {
    let r1 = &data[0];
    let r2 = &data[1];
    let first_two_sum = *r1 + *r2;
    println!("প্রথম দুইটির যোগফল: {}", first_two_sum);
    // এখানে `r1` ও `r2`-এর সর্বশেষ ব্যবহার শেষ! (NLL অনুযায়ী এদের borrow এখানেই শেষ)

    // এখন `data`-কে mutate করা সম্পূর্ণ বৈধ, যদিও একই `{}` ব্লকে আছি!
    data.push(first_two_sum);
    data.len()
}

/// ডিসজয়েন্ট ফিল্ড (Disjoint Struct Fields) borrowing:
/// Struct-এর আলাদা আলাদা ফিল্ড একসাথে `&mut` ও `&` হিসেবে borrow করা যায়।
pub struct Metrics {
    pub requests: u64,
    pub errors: u64,
}

pub fn record_outcome(m: &mut Metrics, is_error: bool) {
    // দুটি ভিন্ন ফিল্ডের আলাদা mutable/immutable borrow compiler বুঝতে পারে
    let req_ref = &mut m.requests;
    let err_ref = &mut m.errors;

    *req_ref += 1;
    if is_error {
        *err_ref += 1;
    }
}

fn main() {
    let mut vec = vec![10, 20, 30];
    let new_len = nll_demo(&mut vec);
    println!("Updated vec (len={}): {:?}", new_len, vec);

    let mut m = Metrics { requests: 0, errors: 0 };
    record_outcome(&mut m, true);
    record_outcome(&mut m, false);
    println!("Metrics => requests: {}, errors: {}", m.requests, m.errors);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nll_demo() {
        let mut v = vec![5, 7];
        assert_eq!(nll_demo(&mut v), 3);
        assert_eq!(v, vec![5, 7, 12]);
    }

    #[test]
    fn test_disjoint_fields() {
        let mut m = Metrics { requests: 10, errors: 1 };
        record_outcome(&mut m, true);
        assert_eq!(m.requests, 11);
        assert_eq!(m.errors, 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Iterator Invalidation Prevention: C++-এ `for (auto& x : vec) { vec.push_back(x); }`
//    লিখলে vector reallocate হয়ে dangling pointer ও Undefined Behavior ঘটে। Rust-এ `for x in &vec`
//    `vec`-কে immutable borrow করে রাখায় ভেতরে `vec.push()` করলে compile error দেয়!
// 2. NLL vs Drop: যে টাইপের custom `Drop` আছে (যেমন `MutexGuard`), তার lifetime শেষ ব্যবহারে
//    শেষ হয় না — lexical scope শেষে `drop()` হওয়া পর্যন্ত টিকে থাকে! তাই লক ধরে রাখতে না চাইলে
//    explicit `drop(guard)` বা ছোট `{}` block ব্যবহার করুন।
