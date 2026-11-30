//! # 016: Functions in Rust (ফাংশন, ডিক্লারেশন ও ফাংশন পয়েন্টার)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Rust-এ ফাংশনগুলো First-Class Citizens। এগুলো যেকোনো অর্ডারে ডিফাইন করা যায়
//! (`main`-এর আগে বা পরে), Nested ফাংশন লেখা যায়, এমনকি Function Pointer (`fn(i32) -> i32`)
//! হিসেবে হায়ার-অর্ডার ফাংশনে পাস করা যায় (শূন্য ক্লোজার ক্যাপচার ওভারহেড সহ)।
//!
//! ## Naming & Style Conventions
//! - ফাংশন ও ভেরিয়েবল নাম: `snake_case` (যেমন `calculate_crc32`)।
//! - প্রতিটি প্যারামিটার ও রিটার্ন টাইপ স্পষ্টভাবে লিখতে হয়।

/// সাধারণ হেল্পার ফাংশন (মেইন ফাংশনের আগে বা পরে যেখানেই থাকুক কল করা যায়)।
fn is_valid_http_port(port: u16) -> bool {
    port >= 1024
}

/// Higher-Order Function: একটি function pointer (`fn(i32) -> i32`) প্যারামিটার হিসেবে নেয়।
fn apply_twice(f: fn(i32) -> i32, value: i32) -> i32 {
    f(f(value))
}

fn double(x: i32) -> i32 {
    x * 2
}

/// Diverging Function (`-> !`): এমন ফাংশন যা কখনোই স্বাভাবিকভাবে রিটার্ন করে না
/// (যেমন `panic!`, `std::process::exit`, বা অসীম ইভেন্ট লুপ)।
fn fail_fast(reason: &str) -> ! {
    panic!("Fatal invariant violation: {}", reason);
}

fn main() {
    // Nested helper function (শুধু এই ফাংশনের স্কোপেই দৃশ্যমান)
    fn format_port_status(port: u16) -> String {
        let kind = if is_valid_http_port(port) {
            "non-privileged"
        } else {
            "privileged (requires root/CAP_NET_BIND_SERVICE)"
        };
        format!("Port {} is {}", port, kind)
    }

    println!("{}", format_port_status(80));
    println!("{}", format_port_status(8080));
    println!("apply_twice(double, 3) = {}", apply_twice(double, 3));

    // Diverging type `!` যেকোনো টাইপে coerce হতে পারে (যেমন match arm-এ):
    let parsed: u32 = match "123".parse() {
        Ok(n) => n,
        Err(_) => fail_fast("unreachable parse failure"),
    };
    println!("Parsed safely: {}", parsed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_port_classification() {
        assert!(!is_valid_http_port(80));
        assert!(!is_valid_http_port(1023));
        assert!(is_valid_http_port(1024));
    }

    #[test]
    fn test_apply_twice() {
        assert_eq!(apply_twice(double, 5), 20);
    }

    #[test]
    #[should_panic(expected = "Fatal invariant violation")]
    fn test_diverging_function_panics() {
        fail_fast("simulated critical error");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Function Pointer (`fn`) vs Closure Traits (`Fn`, `FnMut`, `FnOnce`):
//    `fn(i32) -> i32` হলো একটি concrete pointer যা কোনো environment capture করতে পারে না।
//    তাই লাইব্রেরি API-তে `fn(...)` নেওয়ার চেয়ে generic `F: Fn(...)` নেওয়া বেশি ফ্লেক্সিবল,
//    কারণ `fn` স্বয়ংক্রিয়ভাবে `Fn` ইমপ্লিমেন্ট করে কিন্তু capturing closure `fn`-এ রূপান্তর হয় না!
// 2. Diverging Type `!` (Never Type): `continue`, `break`, `return`, এবং `panic!()`-এর টাইপ
//    হলো `!`—এ কারণেই `let x: i32 = match opt { Some(v) => v, None => return };` কম্পাইল হয়।
