//! # Topic: The Three Ownership Rules (ওনারশিপ-এর তিনটি মূল নিয়ম)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর পুরো Borrow Checker এবং Concurrency safety (Fearless Concurrency) এই
//!   মাত্র ৩টি নিয়মের ওপর দাঁড়িয়ে আছে।
//!
//! ## Core Concepts (The 3 Rules of Ownership):
//! 1. Rust-এ প্রতিটি value-র একজন **Owner** থাকে।
//! 2. যেকোনো সময় কেবল **একজনই** Owner থাকতে পারে (Single Ownership)।
//! 3. Owner scope-এর বাইরে চলে গেলে value-টি **Drop** (মেমরি মুক্ত) হয়ে যায়।

/// Rule 1 & 2 প্রদর্শন: Ownership এক ভেরিয়েবল থেকে অন্যটিতে স্থানান্তর হয়।
pub fn verify_single_owner() -> String {
    let s1 = String::from("Google Systems"); // s1 হলো owner
    let s2 = s1; // Ownership s1 থেকে s2-তে move হলো; s1 এখন invalid!
    // s1 আর ব্যবহার করা যাবে না — এটাই নিশ্চিত করে যে double-free কখনো হবে না।
    s2
}

/// Rule 3 প্রদর্শন: Inner scope থেকে বাইরে ভ্যালু না পাঠালে তা drop হয়,
/// আর রিটার্ন করলে ownership caller-এর কাছে চলে যায়।
pub fn create_and_transfer(prefix: &str) -> String {
    let local = format!("{}: Ownership Transferred", prefix);
    local // Ownership ফাংশনের বাইরে move হয়ে রিটার্ন হচ্ছে (drop হচ্ছে না)
}

/// Early drop (`std::mem::drop`) ব্যবহার করে memory আগেভাগেই মুক্ত করা।
pub fn early_release_demo() -> usize {
    let large_vec = vec![1_u8; 1024];
    let len = large_vec.len();

    // কাজ শেষ হওয়ায় scope শেষের আগেই explicit drop
    drop(large_vec);

    // drop-এর পরে `large_vec` ব্যবহার করা অসম্ভব (compiler আটকে দেবে)
    len
}

fn main() {
    let owned = verify_single_owner();
    println!("Rule 1 & 2: {}", owned);

    let received = create_and_transfer("Production");
    println!("Rule 3 (Return transfer): {}", received);

    let released_size = early_release_demo();
    println!("Early dropped vector size was: {} bytes", released_size);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ownership_transfer() {
        let res = verify_single_owner();
        assert_eq!(res, "Google Systems");
    }

    #[test]
    fn test_create_and_transfer() {
        let s = create_and_transfer("Test");
        assert!(s.starts_with("Test:"));
    }

    #[test]
    fn test_early_release() {
        assert_eq!(early_release_demo(), 1024);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Double-Free Prevention: C++-এ shallow copy করলে দুটো pointer একই heap memory-কে
//    পয়েন্ট করে ও দুবার `free()` হয়ে crash করে। Rust-এ `s2 = s1` করলে `s1` invalidate
//    হয়ে যায়, তাই কেবল `s2`-ই drop হয় — zero runtime cost-এ 100% safe!
// 2. Shadowing vs Mutation: `let x = ...; let x = ...;` করলে আগের `x` সাথে সাথে
//    drop হয় না, বরং আগের binding কেবল inaccessible হয় (scope শেষে LIFO-তে drop হয়)।
