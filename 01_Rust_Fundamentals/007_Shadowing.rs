//! # 007: Variable Shadowing (ভেরিয়েবল শ্যাডোইং)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! নতুন প্রোগ্রামাররা প্রায়ই `mut` এবং `shadowing`-কে গুলিয়ে ফেলেন।
//! Shadowing (`let x = ...; let x = ...;`) আপনাকে **একই নাম ব্যবহার করে ভ্যালুর Type পরিবর্তন**
//! করতে দেয় (যেমন `&str` থেকে পার্স করে `u32`), এবং ট্রান্সফরমেশন শেষে ভেরিয়েবলটি আবার
//! **immutable** থাকে! এটি কোডে `raw_port`, `parsed_port`, `final_port` এর মতো অহেতুক নাম এড়ায়।
//!
//! ## Shadowing vs `mut`
//! - `mut`: একই টাইপের ভ্যালু মেমোরিতে আপডেট করে (Type পরিবর্তন করা যায় না)।
//! - `Shadowing`: সম্পূর্ণ নতুন ভেরিয়েবল তৈরি করে; আগের নামটিকে বর্তমান স্কোপে ঢেকে দেয়।
//!   নতুন ভেরিয়েবল ভিন্ন টাইপের হতে পারে এবং `mut` না লিখলে immutable থাকে।

/// স্ট্রিং ইনপুট পার্স করে ও নিরাপদ রেঞ্জে ট্রান্সফর্ম করে (Shadowing প্যাটার্ন)।
fn parse_and_double_timeout(raw_ms: &str) -> Result<u64, &'static str> {
    // ধাপ ১: whitespace ট্রিম করা (`&str` -> `&str`)
    let timeout = raw_ms.trim();
    if timeout.is_empty() {
        return Err("Timeout string cannot be empty");
    }

    // ধাপ ২: Shadowing দিয়ে একই নামে `&str` থেকে `u64`-এ রূপান্তর!
    let timeout: u64 = timeout.parse().map_err(|_| "Invalid unsigned integer")?;

    // ধাপ ৩: ডাবল করা ও সর্বোচ্চ 30_000 ms-এ সীমাবদ্ধ রাখা (এখনও immutable!)
    let timeout = timeout.saturating_mul(2).min(30_000);
    Ok(timeout)
}

fn main() {
    let config_val = "  2500 ";
    println!("Parsed timeout: {:?}", parse_and_double_timeout(config_val));

    // Inner Scope Shadowing ডেমো: ভেতরের স্কোপ শেষ হলে বাইরের ভেরিয়েবল অক্ষত থাকে!
    let env = "production";
    {
        let env = 42; // ভেতরের স্কোপে টাইপ বদলে `i32` হলো
        println!("Inner shadowed env: {}", env);
    }
    println!("Outer env remains untouched: {}", env);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shadowing_pipeline() {
        assert_eq!(parse_and_double_timeout(" 500 "), Ok(1000));
        assert_eq!(parse_and_double_timeout("20000"), Ok(30_000));
        assert!(parse_and_double_timeout("  ").is_err());
        assert!(parse_and_double_timeout("abc").is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Memory & Drop Timing: আপনি যখন `let x = String::from("a"); let x = 5;` লেখেন,
//    প্রথম `String`-টি সাথে সাথে drop হয় না—এটি তার স্কোপের শেষ পর্যন্ত মেমোরিতে বেঁচে থাকে।
//    বড় হেপ-অ্যালোকেশন (যেমন বিশাল `Vec<u8>`) শ্যাডো করার আগে চাইলে `drop(x)` দিয়ে মেমোরি
//    সাথে সাথে ফ্রি করতে পারেন।
// 2. Pitfall: `let mut spaces = "   "; spaces = spaces.len();` কম্পাইল এরর দেবে কারণ `mut`
//    ভেরিয়েবলের টাইপ (`&str` -> `usize`) বদলাতে পারে না; এখানে `let spaces = spaces.len();` লাগবে।
