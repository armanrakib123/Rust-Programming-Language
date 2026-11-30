//! # Immutable & Mutable Capture (ইমিউটেবল ও মিউটেবল ক্যাপচার ও Borrow Checker)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - ক্লোজার যখন `&mut T` capture করে, তখন যতক্ষণ না সেই ক্লোজারের শেষ ব্যবহার (last use)
//!   শেষ হচ্ছে, ততক্ষণ বাইরের কোড ওই ভেরিয়েবলটি পড়তেও (`&T`) পারে না!
//! - Non-Lexical Lifetimes (NLL) কীভাবে ক্লোজার ও borrow checker-এর মধ্যে কাজ করে তা
//!   বোঝা Rust debugging-এ সময় বাঁচায়।
//!
//! Core Concepts:
//! - একাধিক immutable-capturing ক্লোজার একই সাথে থাকতে পারে (Shared Read)।
//! - একটি mutable-capturing ক্লোজার active থাকলে অন্য কোনো `&` বা `&mut` borrow থাকতে পারবে না।
//! - NLL অনুযায়ী, ক্লোজারের শেষ কলের পরপরই mutable borrow release হয়ে যায় (scope শেষ হওয়ার আগেই)।
//!
//! Time & Space Complexity:
//! - Compile-time borrow checking (`O(0)` runtime overhead)।

/// একটি Event Stream প্রসেস করে এবং mutable state (accumulator ও error count) আপডেট করে
pub fn process_events_with_mut_closure(events: &[i32]) -> (i32, usize) {
    let mut running_sum = 0i32;
    let mut negative_count = 0usize;

    // এখানে `record` ক্লোজারটি `running_sum` এবং `negative_count` দুটিকেই `&mut` capture করেছে।
    // লক্ষ্য করুন: `let mut record = ...` লিখতে হবে কারণ `FnMut` কল করতে binding mutable হওয়া দরকার!
    let mut record = |val: i32| {
        if val < 0 {
            negative_count += 1;
        } else {
            running_sum = running_sum.saturating_add(val);
        }
    };

    // এখানে আপনি `println!("{}", running_sum)` লিখতে পারবেন না, কারণ `record` এখনো active!
    for &ev in events {
        record(ev);
    }
    // NLL: উপরে `record`-এর শেষ ব্যবহার হয়ে গেছে, তাই এখন `running_sum` ও `negative_count`
    // আবার পড়া বৈধ!
    (running_sum, negative_count)
}

fn main() {
    // ১. Immutable capture: একাধিক read-only borrow একসাথে বৈধ
    let config_env = String::from("staging");
    let check_a = || config_env.starts_with("stag");
    let check_b = || config_env.len();
    println!("Original: {}, check_a: {}, len: {}", config_env, check_a(), check_b());

    // ২. Mutable capture + NLL lifetime release
    let events = [10, -2, 25, -5, 15];
    let (sum, negs) = process_events_with_mut_closure(&events);
    println!("Positive sum: {}, Negatives skipped: {}", sum, negs);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutable_capture_nll() {
        let (sum, negs) = process_events_with_mut_closure(&[100, -1, -2, 50]);
        assert_eq!(sum, 150);
        assert_eq!(negs, 2);
    }

    #[test]
    fn test_empty_events_edge_case() {
        let (sum, negs) = process_events_with_mut_closure(&[]);
        assert_eq!(sum, 0);
        assert_eq!(negs, 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Common Pitfall: `let f = || count += 1;` -> Compile Error! কেন? `f` implements `FnMut`,
//    যা কল করতে `&mut self` লাগে; তাই `let mut f = || count += 1;` হতে হবে।
// 2. Interior Mutability Escape Hatch: যদি কোনো API বাধ্যতামূলকভাবে `Fn` (শুধু `&self`) চায়
//    কিন্তু আপনাকে ভেতরে counter বাড়াতে হয় (যেমন test spy বা cache hit counter), তখন
//    `Cell<usize>` বা `AtomicUsize` ব্যবহার করুন।
