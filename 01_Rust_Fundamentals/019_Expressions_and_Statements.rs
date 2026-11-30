//! # 019: Expressions and Statements (এক্সপ্রেশন এবং স্টেটমেন্ট-এর পার্থক্য)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Rust একটি **Expression-Oriented Language** (Lisp/ML/OCaml দ্বারা অনুপ্রাণিত)।
//! C/Java-তে `if/else` বা `{ ... }` শুধু স্টেটমেন্ট, তাই অনেক সময় `let x;` লিখে তারপর
//! `if` ব্লকের ভেতর অ্যাসাইন করতে হয়। Rust-এ `if`, `match`, `{ block }`, এমনকি `loop`
//! সরাসরি ভ্যালু রিটার্ন করে—যা ভেরিয়েবলকে শুরু থেকেই `immutable` রাখতে সাহায্য করে!
//!
//! ## Core Definitions
//! - **Statement**: কোনো কাজ করে কিন্তু কোনো ভ্যালু রিটার্ন করে না (যেমন `let y = 6;`, ফাংশন ডিক্লারেশন)।
//! - **Expression**: ইভ্যালুয়েট হয়ে একটি ভ্যালু উৎপাদন করে (যেমন `5 + 6`, `{ let a = 1; a + 2 }`, `if c { 1 } else { 2 }`)।

/// ব্লক এক্সপ্রেশন দিয়ে ধাপে ধাপে হিসাব করে সরাসরি immutable ভেরিয়েবল তৈরি।
fn compute_shipping_fee(weight_kg: u32, is_express: bool) -> u32 {
    let base_fee = {
        let rate_per_kg = 50;
        let handling = 30;
        // সেমিকোলন ছাড়া শেষ লাইন -> পুরো `{ ... }` ব্লকের ভ্যালু
        weight_kg * rate_per_kg + handling
    };

    // `if` একটি এক্সপ্রেশন; উভয় ব্রাঞ্চের রিটার্ন টাইপ অবশ্যই এক হতে হবে!
    let surcharge = if is_express { 150 } else { 0 };

    base_fee + surcharge
}

/// `loop` ও একটি এক্সপ্রেশন হতে পারে: `break value;` দিয়ে লুপ থেকে সরাসরি ভ্যালু রিটার্ন!
fn find_first_multiple_above(base: u64, threshold: u64) -> u64 {
    let mut factor = 1;
    loop {
        let candidate = base * factor;
        if candidate > threshold {
            break candidate; // `loop` এক্সপ্রেশনের ভ্যালু হিসেবে `candidate` রিটার্ন
        }
        factor += 1;
    }
}

fn main() {
    // 1. Statement-এ মান থাকে না, তাই `let x = (let y = 6);` অবৈধ!
    let _statement_demo = 6;

    // 2. Expression-oriented assignment
    let fee = compute_shipping_fee(3, true);
    println!("Express shipping fee (3kg): {} BDT", fee);

    let mult = find_first_multiple_above(7, 50);
    println!("First multiple of 7 above 50: {}", mult);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expression_based_fee() {
        assert_eq!(compute_shipping_fee(2, false), 130);
        assert_eq!(compute_shipping_fee(2, true), 280);
    }

    #[test]
    fn test_loop_break_with_value() {
        assert_eq!(find_first_multiple_above(7, 50), 56);
        assert_eq!(find_first_multiple_above(10, 0), 10);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Immutability Synergy: `let mut x; if cond { x = 1; } else { x = 2; }` লেখার চেয়ে
//    `let x = if cond { 1 } else { 2 };` লেখা শুধু ছোটই নয়, এটি `x`-কে সম্পূর্ণ `immutable` রাখে
//    এবং নিশ্চিত করে কোনো ব্রাঞ্চে ভ্যালু সেট করতে ভুলে গেলে কোড কম্পাইলই হবে না।
// 2. Pitfall: `if` এক্সপ্রেশন থেকে ভ্যালু নিতে চাইলে `else` ব্রাঞ্চ দেওয়া বাধ্যতামূলক, কারণ `else`
//    না থাকলে কম্পাইলার সেটির টাইপ `()` ধরে নেয়।
// 3. `while` / `for` লুপ থেকে `break value` করা যায় না (কারণ লুপ ০ বার চলতে পারে); শুধু
//    অসীম `loop` থেকেই `break value` বৈধ।
