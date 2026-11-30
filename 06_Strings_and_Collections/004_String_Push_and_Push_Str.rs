//! # 004: `String::push` এবং `String::push_str`
//!
//! এই ফাইলে `String` বড় করার (`push`, `push_str`, `insert`, `pop`, `truncate`) নিয়ম ও capacity growth আলোচনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - String builder প্যাটার্নে `push_str` ব্যবহার করলে amortized `O(1)` time-এ data যুক্ত হয়।
//! - `push_str(&str)` ownership নেয় না, তাই source slice পরে আবার ব্যবহার করা যায়।
//!
//! ## Core Concepts:
//! - `push(char)`: একটি single Unicode scalar value (`char`) শেষে যোগ করে।
//! - `push_str(&str)`: একটি string slice শেষে যোগ করে।
//! - Capacity full হলে Rust সাধারণত capacity দ্বিগুণ (2x growth factor) করে।

/// SQL বা CSV builder-এর মতো করে Efficiently String তৈরি করে
pub fn build_csv_row(fields: &[&str]) -> String {
    // আনুমানিক size হিসাব করে pre-allocate করা ভালো অভ্যাস
    let estimated_len: usize = fields.iter().map(|f| f.len() + 1).sum();
    let mut row = String::with_capacity(estimated_len);

    for (idx, field) in fields.iter().enumerate() {
        if idx > 0 {
            row.push(','); // একটি single char যোগ
        }
        row.push_str(field); // slice যোগ (কোনো ownership নেয় না)
    }
    row
}

/// Path-এর শেষে trailing slash না থাকলে যোগ করে
pub fn ensure_trailing_slash(path: &mut String) {
    if !path.ends_with('/') {
        path.push('/');
    }
}

fn main() {
    let mut buffer = String::from("Rust");
    println!("Start -> '{}' (len={}, cap={})", buffer, buffer.len(), buffer.capacity());

    // push_str ownership নেয় না
    let suffix = " Engineering";
    buffer.push_str(suffix);
    println!("After push_str -> '{}' (suffix still usable: '{}')", buffer, suffix);

    // একটি single Unicode character যোগ করা
    buffer.push('!');
    buffer.push('🚀'); // Multi-byte UTF-8 char (4 bytes)
    println!("After push -> '{}' (len={}, cap={})", buffer, buffer.len(), buffer.capacity());

    // শেষ character-টি তুলে আনা (pop)
    if let Some(last_char) = buffer.pop() {
        println!("Popped char: {}", last_char);
    }

    // CSV row builder ডেমো
    let cols = ["id", "name", "role", "salary"];
    let csv = build_csv_row(&cols);
    println!("CSV Row: {}", csv);

    // Path normalization
    let mut dir = String::from("/var/log/app");
    ensure_trailing_slash(&mut dir);
    println!("Normalized dir: {}", dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_and_push_str() {
        let mut s = String::from("foo");
        s.push_str("bar");
        s.push('!');
        assert_eq!(s, "foobar!");
    }

    #[test]
    fn test_build_csv_row() {
        assert_eq!(build_csv_row(&["a", "b", "c"]), "a,b,c");
        assert_eq!(build_csv_row(&["only"]), "only");
        assert_eq!(build_csv_row(&[]), "");
    }

    #[test]
    fn test_ensure_trailing_slash() {
        let mut p1 = String::from("/tmp");
        ensure_trailing_slash(&mut p1);
        assert_eq!(p1, "/tmp/");

        ensure_trailing_slash(&mut p1);
        assert_eq!(p1, "/tmp/"); // Duplicate slash হবে না
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `s.insert(idx, ch)` এবং `s.remove(idx)` হলো `O(n)` কারণ পরের সব byte shift করতে হয়
//    এবং `idx` অবশ্যই UTF-8 char boundary হতে হবে, নাহলে panic করবে!
// 2. লুপের মধ্যে বারবার `+` operator ব্যবহারের বদলে `mut String`-এ `push_str` ব্যবহার করুন।
// 3. `s.clear()` string-এর length 0 করে দেয়, কিন্তু capacity-টি ধরে রাখে (Reuse করার জন্য দারুণ)।
