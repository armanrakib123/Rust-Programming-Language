//! # 002: String Ownership (`String` vs `&str`)
//!
//! এই ফাইলে Heap-allocated `String`-এর Ownership, Move Semantics এবং Borrowing নিয়মাবলি আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - C++-এ `std::string` copy করলে deep copy হতে পারে, কিন্তু Rust-এ `String` assignment মানেই **Move** (O(1) pointer copy, কোনো heap clone নয়)।
//! - Memory leak বা Double-free ছাড়াই RAII (Resource Acquisition Is Initialization) প্যাটার্নে Heap memory মুক্ত হয়।
//!
//! ## Core Concepts:
//! - `String` Stack-এ ৩টি word রাখে: `ptr` (Heap address), `len` (ব্যবহৃত byte), `capacity` (মোট বরাদ্দকৃত byte) = 24 bytes (64-bit)।
//! - `String` `Copy` trait implement করে না; শুধু `Clone` করে।

/// Ownership গ্রহণ করে (Move) এবং পরিবর্তিত String ফেরত দেয়
pub fn append_domain(mut username: String, domain: &str) -> String {
    username.push('@');
    username.push_str(domain);
    // Ownership caller-এর কাছে ফেরত যাচ্ছে
    username
}

/// Ownership না নিয়ে শুধু Borrow (`&str`) করে length চেক করে
pub fn is_valid_length(s: &str, min_len: usize) -> bool {
    s.len() >= min_len
}

/// Mutable borrow (`&mut String`) ব্যবহার করে in-place modification
pub fn normalize_whitespace_in_place(s: &mut String) {
    let trimmed = s.trim().to_string();
    *s = trimmed;
}

fn main() {
    // Heap-এ একটি নতুন String তৈরি
    let s1 = String::from("engineer");
    println!("s1 stack size: {} bytes", std::mem::size_of::<String>());

    // Borrow করলে ownership হারায় না
    println!("Valid length? {}", is_valid_length(&s1, 5));

    // Move semantics: s1-এর ownership s2-তে চলে যাবে
    let s2 = s1;
    // println!("{}", s1); // Compile Error: borrow of moved value `s1`!
    println!("Moved to s2: {}", s2);

    // Explicit Deep Copy (Heap allocation ঘটে - O(n))
    let s3 = s2.clone();
    println!("s2: {}, s3 (cloned): {}", s2, s3);

    // Ownership transfer করে ফেরত নেওয়া
    let email = append_domain(s2, "google.com");
    println!("Email: {}", email);

    // Mutable borrow উদাহরণ
    let mut raw = String::from("   clean_code   ");
    normalize_whitespace_in_place(&mut raw);
    println!("Normalized: '{}'", raw);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_domain_moves_and_returns() {
        let user = String::from("alice");
        let email = append_domain(user, "meta.com");
        assert_eq!(email, "alice@meta.com");
    }

    #[test]
    fn test_normalize_in_place() {
        let mut text = String::from("  rust  ");
        normalize_whitespace_in_place(&mut text);
        assert_eq!(text, "rust");
    }

    #[test]
    fn test_borrow_does_not_move() {
        let s = String::from("hello");
        assert!(is_valid_length(&s, 3));
        assert_eq!(s, "hello"); // s এখনো valid
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview-এ প্রায়ই জিজ্ঞাসা করা হয়: `String` Stack-এ কত byte নেয়? উত্তর: `3 * usize` (24 bytes on 64-bit: ptr, len, cap)।
// 2. অপ্রয়োজনীয় `.clone()` পারফরম্যান্স নষ্ট করে; শুধু তখনই clone করুন যখন সত্যিই স্বাধীন owned copy দরকার।
// 3. `Drop` trait স্বয়ংক্রিয়ভাবে scope শেষে heap buffer free করে; শুধু যে variable-টির কাছে ownership আছে, সেটিই drop হয়।
