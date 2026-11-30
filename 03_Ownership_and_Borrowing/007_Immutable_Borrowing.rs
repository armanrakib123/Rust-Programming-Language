//! # Topic: Immutable Borrowing (ইমিউটেবল বা শেয়ার্ড বরোয়িং — `&T`)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - প্রতিটি ফাংশন কল-এ ownership ট্রান্সফার করলে ডেটা ব্যবহার করা অসম্ভব হয়ে পড়তো।
//! - Immutable reference (`&T`) কোনো ownership না নিয়েই ডেটা পড়ার (read-only access)
//!   সুযোগ দেয় — zero copy, zero allocation!
//!
//! ## Core Concepts:
//! - Syntax: `&value` (reference তৈরি), `&Type` (type signature)
//! - Borrowing ownership পরিবর্তন করে না; reference scope শেষ হলে মূল ডেটা drop হয় না।
//! - Auto-dereferencing: `.len()` বা method কল করলে Rust স্বয়ংক্রিয়ভাবে `&T` dereference করে।

/// Ownership না নিয়েই `&str` slice পড়ে vowel সংখ্যা গণনা করে।
/// `&String`-এর বদলে `&str` নেওয়াকে **Deref Coercion** বলে — এটি আরও flexible!
pub fn count_vowels(text: &str) -> usize {
    text.chars()
        .filter(|c| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u'))
        .count()
}

/// বড় slice borrow করে গড় (average) বের করে কোনো কপি ছাড়াই।
pub fn calculate_average(numbers: &[i32]) -> Option<f64> {
    if numbers.is_empty() {
        return None;
    }
    let sum: i64 = numbers.iter().map(|&x| x as i64).sum();
    Some(sum as f64 / numbers.len() as f64)
}

fn main() {
    let title = String::from("Algorithms and Data Structures");

    // `title` borrow করে দেওয়া হচ্ছে (`&title` স্বয়ংক্রিয়ভাবে `&str`-এ coerce হয়)
    let vowels = count_vowels(&title);
    println!("'{}'-এ vowel আছে {}টি", title, vowels);

    // `title` এখনো সম্পূর্ণ valid এবং মালিকানা মূল scope-এই আছে!
    println!("Original title এখনো ব্যবহারযোগ্য: {}", title);

    let data = vec![10, 20, 30, 45];
    println!("Average of {:?} = {:?}", data, calculate_average(&data));
    // Literal string-ও `&str` হিসেবে সরাসরি পাস করা যায়
    println!("Vowels in 'Rustacean': {}", count_vowels("Rustacean"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_vowels() {
        assert_eq!(count_vowels("Hello World"), 3);
        assert_eq!(count_vowels("AEIOU"), 5);
        assert_eq!(count_vowels("xyz"), 0);
    }

    #[test]
    fn test_calculate_average() {
        assert_eq!(calculate_average(&[]), None);
        assert_eq!(calculate_average(&[10, 20, 30]), Some(20.0));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Prefer `&str` over `&String` and `&[T]` over `&Vec<T>`: ফাংশন parameter-এ `&String`
//    লিখলে শুধু `String`-ই পাস করা যায়, কিন্তু `&str` লিখলে `String`, `&str`, string slice
//    সবই পাস করা যায় (Deref Coercion-এর মাধ্যমে)। একইভাবে `&Vec<T>`-এর বদলে `&[T]` ব্যবহার করুন।
// 2. Read-Only Guarantee: `&T` থাকলে কেবল পড়া যাবে (যদি ভেতরে `Cell`/`RefCell`/`Mutex` না থাকে);
//    এটি compile-time-এ data race প্রতিরোধ করে।
