//! # Topic: Dangling References Prevention (ড্যাংলিং রেফারেন্স প্রতিরোধ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - C/C++-এ কোনো local variable-এর pointer (`&local`) ফাংশন থেকে রিটার্ন করা
//!   সবচেয়ে ভয়ঙ্কর Undefined Behavior ও Security Vulnerability (CVE)-এর উৎস।
//! - Rust-এর compiler **Lifetime Analysis** ব্যবহার করে compile-time-এই নিশ্চিত করে
//!   যে কোনো reference তার মূল ডেটার (owner) চেয়ে বেশি সময় বাঁচতে পারবে না!
//!
//! ## Core Concepts:
//! - Dangling pointer কী এবং কেন Rust তা compile-time-এ আটকে দেয়।
//! - সমাধান: Reference (`&String`) না পাঠিয়ে Ownership (`String`) রিটার্ন করা,
//!   অথবা `'static` string literal (`&'static str`) ব্যবহার করা, অথবা caller-এর দেওয়া
//!   input reference থেকে slice রিটার্ন করা।

/// ভুল উদাহরণ (Compile Error দেয়):
/// ```compile_fail
/// fn dangling() -> &String {
///     let s = String::from("hello");
///     &s // <-- `s` এই ফাংশন শেষে drop হয়ে যাবে, তাই `&s` হবে dangling!
/// }
/// ```
/// সঠিক সমাধান ১: সরাসরি Ownership রিটার্ন করা (`String`)।
pub fn create_owned_greeting(name: &str) -> String {
    let s = format!("স্বাগতম, {}!", name);
    s // Ownership caller-এর কাছে move হচ্ছে; কোনো dangling reference নেই!
}

/// সঠিক সমাধান ২: Compile-time constant হলে `&'static str` রিটার্ন করা যায়।
/// Static string binary-র read-only data segment-এ প্রোগ্রামের পুরো আয়ুষ্কাল ধরে থাকে।
pub fn get_static_banner() -> &'static str {
    "FAANG Systems Engineering in Rust"
}

/// সঠিক সমাধান ৩: Caller-এর দেওয়া valid buffer-এর অংশ (`&'a str`) রিটার্ন করা।
pub fn first_word<'a>(text: &'a str) -> &'a str {
    match text.find(' ') {
        Some(idx) => &text[..idx],
        None => text,
    }
}

fn main() {
    // 1. Owned String রিটার্ন (safe)
    let greeting = create_owned_greeting("Engineer");
    println!("{}", greeting);

    // 2. Static lifetime reference (safe)
    let banner = get_static_banner();
    println!("{}", banner);

    // 3. Input-tied lifetime slice (safe)
    let sentence = String::from("Ownership prevents dangling pointers");
    let word = first_word(&sentence);
    println!("First word: '{}'", word);

    // নিচের প্যাটার্নটি compile হবে না যদি `word` পরে ব্যবহার হয়:
    // drop(sentence);
    // println!("{}", word); // Error: `sentence` dropped while still borrowed by `word`!
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_owned_and_static() {
        assert_eq!(create_owned_greeting("Rust"), "স্বাগতম, Rust!");
        assert!(!get_static_banner().is_empty());
    }

    #[test]
    fn test_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("singleword"), "singleword");
        assert_eq!(first_word(""), "");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Does Not Live Long Enough": এই বিখ্যাত Rust error-টির মানে হলো একটি reference
//    তার owner-এর scope-এর বাইরে যাওয়ার চেষ্টা করছে। সমাধান: ফাংশন থেকে `&T`-এর বদলে
//    `T` রিটার্ন করুন অথবা owner-কে outer scope-এ declare করুন।
// 2. Lifetime Elision: `fn first_word(text: &str) -> &str` লিখলেও Rust স্বয়ংক্রিয়ভাবে
//    input এবং output-এ একই lifetime `'a` বসিয়ে দেয় (Lifetime Elision Rule #2)।
// 3. Static ≠ Immutable Forever: `'static` মানে ডেটা প্রোগ্রামের শেষ পর্যন্ত বৈধ
//    (যেমন string literal বা `Box::leak`), তবে `'static` মানেই `T: 'static` reference নয় —
//    যেকোনো owned `String` বা `i32`-ও `'static` trait bound পূরণ করে!
