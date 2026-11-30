//! # 014: Lifetime in Closures (ক্লোজারে লাইফটাইম ও ক্যাপচারিং)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ প্রতিটি Closure হলো compiler-এর তৈরি একটি anonymous struct যা captured variables-গুলো
//! reference (`Fn`, `FnMut`) বা value (`FnOnce`) হিসেবে ধরে রাখে।
//! যখন আপনি কোনো ফাংশন থেকে closure return করেন (`impl Fn(...) -> ...`) অথবা callback পাঠান,
//! তখন closure-এর captured lifetime-এর সাথে `+ 'a` bound না দিলে compile error আসে।
//!
//! ## Core Concepts:
//! - Closure তার environment থেকে reference capture করলে সেই closure-এর lifetime captured
//!   reference-এর lifetime-এর সাথে বাঁধা থাকে।
//! - Return type হিসেবে `impl Fn(...) + 'a` ব্যবহার করতে হয় যখন closure একটি `'a` reference ধরে রাখে।
//! - `move` keyword দিলে ownership transfer হয়, ফলে closure প্রায়ই `'static` হয়ে যায়।

/// একটি `'a` lifetime-এর prefix reference capture করে closure তৈরি ও return করছে।
/// এখানে `+ 'a` লেখা বাধ্যতামূলক, নইলে `impl Fn` বুঝবে না যে return করা closure-টি `prefix`-এর ওপর নির্ভরশীল।
fn make_prefix_checker<'a>(prefix: &'a str) -> impl Fn(&str) -> bool + 'a {
    move |candidate: &str| candidate.starts_with(prefix)
}

/// Owned `String` `move` করে `'static` closure তৈরি করা।
/// যেহেতু কোনো reference captured নয়, এটি `thread::spawn`-এও পাঠানো সম্ভব!
fn make_owned_formatter(tag: String) -> impl Fn(&str) -> String + 'static {
    move |msg: &str| format!("[{}] {}", tag, msg)
}

/// Closure parameter গ্রহণ করা ফাংশন: এখানে `F` এমন একটি closure যা borrowed `&str` নিয়ে `usize` ফেরত দেয়।
fn apply_to_slice<F>(items: &[&str], mut f: F) -> Vec<usize>
where
    F: FnMut(&str) -> usize,
{
    items.iter().map(|&s| f(s)).collect()
}

fn main() {
    println!("=== 014: Lifetime in Closures ===");

    let prefix = String::from("err_");
    let is_error_code = make_prefix_checker(&prefix);
    println!("err_404? {}", is_error_code("err_404"));
    println!("ok_200? {}", is_error_code("ok_200"));

    let fmt = make_owned_formatter(String::from("AUTH"));
    println!("{}", fmt("User logged in"));

    let words = ["apple", "banana", "rust"];
    let mut call_count = 0;
    // `call_count`-কে mutably borrow করে closure তৈরি হয়েছে (`FnMut`)
    let lengths = apply_to_slice(&words, |w| {
        call_count += 1;
        w.len()
    });
    println!("Lengths: {:?}, Calls: {}", lengths, call_count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_borrowed_closure_return() {
        let p = String::from("api_");
        let checker = make_prefix_checker(&p);
        assert!(checker("api_v1"));
        assert!(!checker("web_v1"));
    }

    #[test]
    fn test_owned_static_closure() {
        let f = make_owned_formatter(String::from("TAG"));
        assert_eq!(f("hello"), "[TAG] hello");
    }

    #[test]
    fn test_fnmut_capture() {
        let mut sum = 0;
        let _ = apply_to_slice(&["ab", "cde"], |s| {
            sum += s.len();
            s.len()
        });
        assert_eq!(sum, 5);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust 2021 Edition-এর Disjoint Capture: Rust 2021 থেকে closure পুরো struct না ধরে কেবল
//    যে field ব্যবহার করে (`s.x`) শুধু সেটাই capture করে! এতে অপ্রয়োজনীয় borrow conflict কমে যায়।
// 2. Common Pitfall: `fn make_cb() -> impl Fn(&str) -> &str` লিখে ভেতরে `{ |s| s }` দিলে অনেক সময়
//    compiler closure-এর parameter ও return lifetime মেলাতে পারে না (higher-ranked lifetime inference সীমাবদ্ধতা)।
//    এক্ষেত্রে helper function বা explicit `for<'a>`-এর প্রয়োজন হয়।
