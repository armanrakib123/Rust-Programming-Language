//! # 005: String Concatenation (`+`, `format!`, `concat`, `join`)
//!
//! এই ফাইলে একাধিক String বা `&str` জোড়া লাগানোর সব উপায় এবং `+` operator-এর Ownership আচরণ ব্যাখ্যা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - `+` operator বাম দিকের `String`-এর ownership **move** করে নেয় (`fn add(self, s: &str) -> String`)!
//! - বড় লুপে ভুলভাবে `s = s + "a"` বা `format!` ব্যবহার করলে `O(n^2)` allocation overhead হতে পারে।
//!
//! ## Core Concepts:
//! - `s1 + &s2`: `s1` moved হয়, `&s2` (`&String` -> `&str` Deref coercion) borrowed থাকে।
//! - `format!`: কোনো input-এর ownership নেয় না, তবে সবসময় নতুন `String` allocate করে।
//! - `[&str]::join(sep)` ও `concat()`: slice-এর সব element একসাথে pre-calculated capacity-তে জোড়া লাগায়।

/// `+` operator ব্যবহার করে concatenation (বাম দিকের String moved হয়)
pub fn concat_with_plus(first: String, second: &str) -> String {
    // first-এর internal buffer-এই second append হয় (যদি capacity থাকে), তাই এটি বেশ fast!
    first + " " + second
}

/// `format!` ব্যবহার করে (কোনো variable move হয় না)
pub fn format_full_name(first: &str, middle: Option<&str>, last: &str) -> String {
    match middle {
        Some(m) => format!("{} {} {}", first, m, last),
        None => format!("{} {}", first, last),
    }
}

/// Efficiently অনেকগুলো string slice জোড়া লাগানো (`join` ও `concat`)
pub fn join_urls(base: &str, segments: &[&str]) -> String {
    let joined_path = segments.join("/");
    [base.trim_end_matches('/'), &joined_path].join("/")
}

fn main() {
    // ১. `+` operator ও Deref Coercion
    let s1 = String::from("System");
    let s2 = String::from("Design");
    // এখানে s1 moved হয়েছে, কিন্তু &s2 (&String -> &str) borrow হয়েছে
    let combined = s1 + " " + &s2;
    println!("Combined with +: {}", combined);
    println!("s2 এখনো valid: {}", s2);
    // println!("{}", s1); // Error: s1 moved!

    // ২. `format!` macro (কোনো ownership হারায় না)
    let a = String::from("Tic");
    let b = String::from("Tac");
    let c = String::from("Toe");
    let game = format!("{}-{}-{}", a, b, c);
    println!("Game: {} (originals still valid: {}, {}, {})", game, a, b, c);

    // ৩. `concat()` এবং `join()` (Compile-time/Slice-based)
    let static_parts = ["https://", "api.", "example.com"];
    println!("concat(): {}", static_parts.concat());

    let url = join_urls("https://api.google.com/", &["v1", "users", "profile"]);
    println!("Joined URL: {}", url);

    // ৪. Full name formatting
    println!("Name: {}", format_full_name("Ada", None, "Lovelace"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concat_with_plus() {
        let res = concat_with_plus(String::from("Hello"), "Rust");
        assert_eq!(res, "Hello Rust");
    }

    #[test]
    fn test_format_full_name() {
        assert_eq!(format_full_name("Alan", Some("Mathison"), "Turing"), "Alan Mathison Turing");
        assert_eq!(format_full_name("Grace", None, "Hopper"), "Grace Hopper");
    }

    #[test]
    fn test_join_urls() {
        let u = join_urls("https://site.com/", &["api", "v2"]);
        assert_eq!(u, "https://site.com/api/v2");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Question: `s1 + &s2` কেন কাজ করে যেখানে `&s2`-এর type `&String`?
//    উত্তর: `Add::add(self, rhs: &str)`-এ Deref Coercion-এর মাধ্যমে `&String` স্বয়ংক্রিয়ভাবে `&str`-এ পরিণত হয়।
// 2. দুটি `String` সরাসরি `s1 + s2` করা যায় না; দ্বিতীয়টি অবশ্যই `&str` হতে হবে।
// 3. বড় list-এর জন্য `vec.join(", ")` ব্যবহার করুন—এটি আগে থেকেই মোট byte length হিসাব করে মাত্র একবার allocate করে!
