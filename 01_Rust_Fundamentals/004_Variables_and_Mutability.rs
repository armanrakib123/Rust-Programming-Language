//! # 004: Variables and Mutability (ভেরিয়েবল এবং মিউটেবিলিটি)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! C++, Java, বা Python-এ ভেরিয়েবল ডিফল্টভাবে mutable (পরিবর্তনযোগ্য), যা বড় কনকারেন্ট
//! প্রোগ্রামে অনিচ্ছাকৃত স্টেট পরিবর্তনের (accidental mutation) মূল কারণ।
//! Rust-এ **"Immutable by Default"** দর্শন ব্যবহার করা হয়—কোনো ভেরিয়েবল বদলাতে চাইলে
//! স্পষ্টভাবে `mut` লিখতে হয়, যা কোডের রিডেবিলিটি ও কম্পাইলার অপ্টিমাইজেশন বাড়ায়।
//!
//! ## Memory Behavior
//! - `let x = 10;` -> Stack-এ `10` সংরক্ষিত হয় (Copy type)। কম্পাইলার জানে `x` বদলাবে না।
//! - `let mut y = 20;` -> Stack-এ `20` সংরক্ষিত হয়, তবে ইন-প্লেস মডিফিকেশন অনুমোদিত।

/// `mut` ব্যবহার করে ইন-প্লেস কাউন্টার আপডেট এবং ইমিউটেবল রেফারেন্সের পার্থক্য দেখায়।
fn accumulate_bounded(values: &[i32], max_cap: i32) -> i32 {
    // `total` পরিবর্তন হবে তাই `mut` জরুরি; `max_cap` কখনো বদলাবে না তাই immutable।
    let mut total = 0;

    for &v in values {
        // Overflow বা cap অতিক্রম না করার জন্য saturating_add ব্যবহার
        total = total.saturating_add(v).min(max_cap);
    }
    total
}

/// মিউটেবল বাইন্ডিং বনাম মিউটেবল রেফারেন্স (`&mut T`)।
fn reset_if_negative(score: &mut i32) {
    if *score < 0 {
        *score = 0; // Dereference (`*`) করে মূল ভ্যালু আপডেট করা হচ্ছে
    }
}

fn main() {
    let immutable_port = 8080;
    // immutable_port = 9090; // Compile Error: cannot assign twice to immutable variable

    let mut active_connections = 0;
    active_connections += 5;
    println!("Port: {}, Connections: {}", immutable_port, active_connections);

    let mut player_score = -15;
    reset_if_negative(&mut player_score);
    println!("Sanitized score: {}", player_score);

    let sum = accumulate_bounded(&[10, 25, 30], 50);
    println!("Bounded sum: {}", sum);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accumulate_bounded() {
        assert_eq!(accumulate_bounded(&[10, 20], 100), 30);
        assert_eq!(accumulate_bounded(&[40, 30], 50), 50);
        assert_eq!(accumulate_bounded(&[], 50), 0);
    }

    #[test]
    fn test_reset_if_negative() {
        let mut s = -42;
        reset_if_negative(&mut s);
        assert_eq!(s, 0);

        let mut ok = 10;
        reset_if_negative(&mut ok);
        assert_eq!(ok, 10);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interior Mutability: কখনো কখনো একটি immutable রেফারেন্স (`&self`)-এর ভেতর থেকেও
//    ডেটা বদলাতে হয় (যেমন Cache বা Mock counter)। তখন `Cell<T>` বা `RefCell<T>` (single-thread)
//    এবং `Mutex<T>` / `AtomicUsize` (multi-thread) ব্যবহৃত হয়।
// 2. Unused Variable Warning: ইচ্ছাকৃতভাবে অব্যবহৃত ভেরিয়েবলের নামের আগে আন্ডারস্কোর দিন
//    (যেমন `let _unused = 5;`), নইলে `rustc` ওয়ার্নিং দেবে।
// 3. Pitfall: `let _ = x;` এবং `let _x = x;` এক নয়! `_` সাথে সাথে ভ্যালু drop করে (ownership
//    মুভ না করেই ফেলে দেয় বা drop হয় না), কিন্তু `_x` স্কোপের শেষ পর্যন্ত ভ্যালু ধরে রাখে।
