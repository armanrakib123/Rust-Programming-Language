//! # 006: Macro Hygiene (ম্যাক্রো হাইজিন — Variable Capture প্রতিরোধ)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - C/C++-এর `#define SWAP(a,b)` ম্যাক্রো unhygienic হওয়ায় ভেতরের variable নাম caller-এর
//!   variable-কে overwrite করে ভয়ঙ্কর বাগ তৈরি করে।
//! - Rust-এর `macro_rules!` **Partially Hygienic**: ম্যাক্রোর ভেতর তৈরি করা local variable-গুলো
//!   caller-এর scope-এর একই নামের variable-এর সাথে conflict করে না!

macro_rules! hygienic_double {
    ($val:expr) => {{
        // এই `temp` আর caller-এর `temp` সম্পূর্ণ আলাদা syntax context-এ থাকে!
        let temp = $val * 2;
        temp
    }};
}

/// Caller-এর scope-এর variable ম্যাক্রোতে পাস করতে চাইলে explicit `$var:ident` নিতে হয়।
macro_rules! increment_var {
    ($var:ident) => {
        $var += 1;
    };
}

fn main() {
    let temp = 10;
    let doubled = hygienic_double!(temp);
    // ম্যাক্রোর ভেতরের `let temp = ...` caller-এর `temp`-কে বদলায়নি!
    println!("Caller temp: {}, Doubled: {}", temp, doubled);

    let mut count = 5;
    increment_var!(count);
    println!("Incremented count: {}", count);
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_hygiene() {
        let temp = 7;
        let res = hygienic_double!(temp);
        assert_eq!(temp, 7);
        assert_eq!(res, 14);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Item definitions (যেমন struct/fn/mod নাম) `macro_rules!`-এ পুরোপুরি hygienic নয়, কিন্তু
//    `let` bindings সম্পূর্ণ hygienic!
