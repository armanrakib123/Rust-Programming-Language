//! # `move` Closures (`move || ...` ও Ownership Transfer)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Multithreading (`std::thread::spawn`), async tasks (`tokio::spawn`), বা ফাংশন থেকে
//!   ক্লোজার রিটার্ন (`impl Fn() -> ...`) করার সময় ক্লোজারটি caller-এর stack frame-এর চেয়ে
//!   বেশি সময় বেঁচে থাকতে পারে (`'static` lifetime requirement)!
//! - তাই `move` keyword দিয়ে ক্লোজারকে বাধ্য করা হয় বাইরের ভেরিয়েবলগুলো borrow না করে
//!   তাদের সম্পূর্ণ ownership নিয়ে নিতে, যাতে কখনো Dangling Pointer না হয়!
//!
//! Core Concepts:
//! - `move |args| body`: ক্লোজারটি তার ভেতরে ব্যবহৃত সব ভেরিয়েবলের ownership move করে নেয়
//!   (যদি `Copy` type হয় তবে copy হয়, নতুবা move হয়)।
//! - গুরুত্বপূর্ণ সূক্ষ্মতা: `move` কেবল **কীভাবে capture করবে** তা নিয়ন্ত্রণ করে; এটি নির্ধারণ
//!   করে না যে ক্লোজারটি `Fn`, `FnMut`, নাকি `FnOnce` হবে! (একটি `move` ক্লোজার এখনো `Fn`
//!   বা `FnMut` হতে পারে যদি body-তে ভেরিয়েবল consume না করে)।
//!
//! Time & Space Complexity:
//! - Ownership transfer (`O(1)` stack move, কোনো deep clone নয়)।

use std::thread;

/// ফাংশন থেকে ক্লোজার রিটার্ন করতে হলে captured ভেরিয়েবলের মালিকানা ক্লোজারের কাছে থাকতে হবে
/// (কারণ ফাংশন রিটার্ন করলেই local stack frame ধ্বংস হয়ে যাবে!)
pub fn make_prefix_formatter(prefix: String) -> impl Fn(&str) -> String {
    // এখানে `move` না দিলে compiler error দেবে কারণ `prefix` borrow করলে তা dangling হতো!
    // লক্ষ্য করুন: `prefix` move হলেও ভেতরে শুধু `&prefix` পড়া হচ্ছে, তাই এটি এখনো `Fn`!
    move |msg: &str| format!("[{}] {}", prefix, msg)
}

/// Multithreaded worker-এ ownership পাঠানো (`'static` bound মেটাতে `move` অপরিহার্য)
pub fn compute_in_background(nums: Vec<i32>) -> i32 {
    let handle = thread::spawn(move || {
        // `nums` এখন নতুন thread-এর মালিকানায়!
        nums.into_iter().sum()
    });
    handle.join().expect("Worker thread panicked")
}

fn main() {
    let warn_fmt = make_prefix_formatter(String::from("WARN"));
    // `warn_fmt` একাধিকবার কল করা যায় কারণ এটি `Fn` (move সত্ত্বেও!)
    println!("{}", warn_fmt("Disk usage at 85%"));
    println!("{}", warn_fmt("High GC latency"));

    let data = vec![10, 20, 30, 40];
    let total = compute_in_background(data);
    println!("Thread computed sum: {}", total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_returned_move_closure_is_reusable_fn() {
        let fmt = make_prefix_formatter(String::from("ERR"));
        assert_eq!(fmt("timeout"), "[ERR] timeout");
        assert_eq!(fmt("eof"), "[ERR] eof");
    }

    #[test]
    fn test_thread_spawn_with_move_closure() {
        assert_eq!(compute_in_background(vec![1, 2, 3, 4, 5]), 15);
        assert_eq!(compute_in_background(vec![]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Classic Misconception: "Move closure মানেই `FnOnce`" — এটি ভুল!
//    `move` নিয়ন্ত্রণ করে capture-time-এ কী হবে (ownership নেবে), আর `Fn`/`FnMut`/`FnOnce`
//    নির্ভর করে call-time-এ ক্লোজারের body ওই captured data দিয়ে কী করে তার উপর।
// 2. Selective Move with Shadowing: আপনি যদি চান কেবল একটি `Arc` বা `String` move হোক এবং
//    অন্য ভেরিয়েবল শুধু clone হয়ে যাক, তবে ক্লোজারের ঠিক আগে `let cloned = x.clone();` করে
//    `move` ক্লোজারে `cloned` ব্যবহার করুন!
