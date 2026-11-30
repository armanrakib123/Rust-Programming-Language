//! # Topic: Ownership in Functions (ফাংশনে ওনারশিপ স্থানান্তর)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - একটি ফাংশনে ভ্যালু পাস করা আর variable-এ assign করা হুবহু একই নিয়মে কাজ করে:
//!   `Copy` টাইপ copy হয়, আর non-`Copy` টাইপ **move** হয়।
//! - কখন ফাংশন Ownership নেবে (`T`, যেমন Builder pattern, destructor, thread spawn) এবং
//!   কখন Borrow নেবে (`&T`), সেই API Design সিদ্ধান্ত FAANG System Design-এ খুবই গুরুত্বপূর্ণ।
//!
//! ## Core Concepts:
//! - Pass-by-Value (Move semantics for non-Copy types)
//! - Pass-by-Value (Copy semantics for `Copy` types)
//! - Consuming Builder / State Transition Pattern (Typestate Pattern-এর ভিত্তি)

/// Typestate Pattern উদাহরণ: Ownership consume করে এক state থেকে আরেক state-এ যায়,
/// ফলে পুরনো invalid state-এ আর কখনো মেথড কল করা যায় না!
pub struct UnverifiedOrder {
    pub order_id: u64,
    pub amount: u64,
}

pub struct VerifiedOrder {
    pub order_id: u64,
    pub amount: u64,
}

/// `self` (by value) গ্রহণ করে — অর্থাৎ `UnverifiedOrder`-কে consume করে `VerifiedOrder` দেয়।
pub fn verify_order(order: UnverifiedOrder) -> Result<VerifiedOrder, &'static str> {
    if order.amount == 0 {
        return Err("অর্ডারের পরিমাণ শূন্য হতে পারবে না");
    }
    Ok(VerifiedOrder {
        order_id: order.order_id,
        amount: order.amount,
    })
}

/// Non-Copy ভ্যালু (String) গ্রহণ করে length প্রিন্ট করে ও drop করে।
pub fn take_ownership(text: String) {
    println!("Inside take_ownership: '{}' (dropped at end)", text);
}

/// Copy ভ্যালু (i32) গ্রহণ করে — caller-এর original variable অক্ষত থাকে।
pub fn make_copy(num: i32) -> i32 {
    num * 2
}

fn main() {
    let s = String::from("Request Payload");
    take_ownership(s);
    // এখানে `s` আর বৈধ নয় কারণ ownership `take_ownership`-এ move হয়ে গেছে

    let x = 21;
    let doubled = make_copy(x);
    println!("x = {} (still valid!), doubled = {}", x, doubled);

    // Typestate ownership transition
    let raw_order = UnverifiedOrder {
        order_id: 9001,
        amount: 1500,
    };
    let verified = verify_order(raw_order).expect("Valid order");
    // `raw_order` এখানে আর অ্যাক্সেস করা যাবে না — দুবার verify হওয়ার bug অসম্ভব!
    println!("Verified Order #{} for ${}", verified.order_id, verified.amount);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typestate_verify_order() {
        let valid = UnverifiedOrder { order_id: 1, amount: 100 };
        let res = verify_order(valid);
        assert!(res.is_ok());

        let invalid = UnverifiedOrder { order_id: 2, amount: 0 };
        assert!(verify_order(invalid).is_err());
    }

    #[test]
    fn test_make_copy() {
        let n = 15;
        assert_eq!(make_copy(n), 30);
        assert_eq!(n, 15);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Typestate Pattern (Compile-Time State Machine): HTTP request builder বা DB transaction
//    API ডিজাইনে `self` consume করলে "send before setting URL" বা "commit twice"-এর মতো
//    runtime bug-কে compile-time error-এ পরিণত করা যায়!
// 2. When to Take Ownership (`T`):
//    - যখন ফাংশনটি ডেটা স্টোর করবে (যেমন struct field বা `Vec::push`),
//    - যখন thread-এ পাঠাবে (`std::thread::spawn`),
//    - অথবা যখন conversion/transformation করবে (`into_bytes`)।
//    অন্য সব ক্ষেত্রে `&T` বা `&mut T` নিন।
