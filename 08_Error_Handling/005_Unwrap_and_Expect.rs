//! # `unwrap()` and `expect()` - কখন ব্যবহার করবেন এবং কখন এড়িয়ে চলবেন
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! নতুন Rust ডেভেলপাররা প্রায়ই কম্পাইলারকে খুশি করতে `.unwrap()` ব্যবহার করেন, যা Production
//! সার্ভারে অপ্রত্যাশিত ক্র্যাশের প্রধান কারণ। FAANG কোড রিভিউতে প্রোডাকশন পাথে অযৌক্তিক
//! `.unwrap()` সাধারণত রিজেক্ট করা হয় (Clippy lint: `clippy::unwrap_used`)।
//!
//! ## Core Concepts:
//! 1. **`unwrap()`**: `Ok(v)` বা `Some(v)` হলে `v` রিটার্ন করে, নতুবা জেনেরিক মেসেজসহ `panic!` করে।
//! 2. **`expect("reason")`**: `unwrap()`-এর মতোই, তবে কাস্টম কনটেক্সট মেসেজ দেয়।
//!    কেন প্যানিক হওয়া অসম্ভব (invariant) তা ব্যাখ্যা করতে `expect` ব্যবহার করা হয়।
//! 3. **নিরাপদ বিকল্প**: `unwrap_or`, `unwrap_or_default`, `unwrap_or_else`, `?`, এবং `match`।

use std::net::IpAddr;
use std::str::FromStr;

/// Compile-time বা Static কনস্ট্যান্ট পার্সিং: এখানে আমরা ১০০% নিশ্চিত যে স্ট্রিংটি বৈধ IP।
/// এই ধরনের ক্ষেত্রে `unwrap()`-এর বদলে `expect()` দিয়ে ইনভ্যারিয়েন্ট ডকুমেন্ট করা উত্তম।
fn default_localhost_ip() -> IpAddr {
    IpAddr::from_str("127.0.0.1")
        .expect("হোস্ট লোকালহোস্ট IP '127.0.0.1' সর্বদা একটি বৈধ IPv4 ঠিকানা")
}

/// Regex বা আগে থেকেই চেক করা কন্ডিশন (Proof by construction):
/// ভেক্টর খালি নয় তা আগেই চেক করা হয়েছে, তাই `first()`-এ `expect` নিরাপদ।
fn find_max_verified(numbers: &[i32]) -> Option<i32> {
    if numbers.is_empty() {
        return None;
    }
    // যেহেতু উপরে `is_empty()` চেক করা হয়েছে, তাই `iter().max()` কখনোই `None` হতে পারে না।
    let max_val = *numbers
        .iter()
        .max()
        .expect("নন-এম্পটি স্লাইসে সর্বদা একটি সর্বোচ্চ মান থাকবে");
    Some(max_val)
}

/// Production-এ ডাইনামিক ইউজার ইনপুটের জন্য কখনোই `unwrap`/`expect` ব্যবহার করা যাবে না।
/// এর বদলে `unwrap_or_else` বা `Result` প্রোপাগেশন ব্যবহার করুন।
fn parse_port_with_fallback(port_env: Option<&str>) -> u16 {
    port_env
        .and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|&p| p > 0)
        .unwrap_or_else(|| {
            // ডিফল্ট পোর্ট ৮০৮০ ব্যবহার (Lazy fallback, কোনো প্যানিক নেই)
            8080
        })
}

fn main() {
    println!("=== unwrap() vs expect() ও নিরাপদ বিকল্প ===");

    // ১. ইনভ্যারিয়েন্ট-ডকুমেন্টেড expect()
    let ip = default_localhost_ip();
    println!("ডিফল্ট IP: {}", ip);

    // ২. Proof-by-construction উদাহরণ
    let scores = [45, 92, 78, 88];
    println!("সর্বোচ্চ স্কোর: {:?}", find_max_verified(&scores));
    println!("খালি স্কোর: {:?}", find_max_verified(&[]));

    // ৩. নিরাপদ ফলব্যাক (কোনো ক্র্যাশ ঝুঁকি নেই)
    println!("পোর্ট ('9090'): {}", parse_port_with_fallback(Some("9090")));
    println!("পোর্ট ('invalid'): {}", parse_port_with_fallback(Some("invalid")));
    println!("পোর্ট (None): {}", parse_port_with_fallback(None));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_localhost_ip() {
        assert!(default_localhost_ip().is_loopback());
    }

    #[test]
    fn test_find_max_verified() {
        assert_eq!(find_max_verified(&[1, 9, 3]), Some(9));
        assert_eq!(find_max_verified(&[]), None);
    }

    #[test]
    fn test_port_fallback() {
        assert_eq!(parse_port_with_fallback(Some("3000")), 3000);
        assert_eq!(parse_port_with_fallback(Some("0")), 8080);
        assert_eq!(parse_port_with_fallback(Some("abc")), 8080);
        assert_eq!(parse_port_with_fallback(None), 8080);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ Google-এর স্টাইল গাইড অনুযায়ী: টেস্ট কোডে (`#[test]`) `unwrap()`/`expect()` গ্রহণযোগ্য,
//    কিন্তু প্রোডাকশন কোডে কেবল তখনই `expect()` ব্যবহার করুন যখন আপনি গাণিতিকভাবে প্রমাণ করতে পারেন
//    যে এটি `Err`/`None` হতে পারে না—এবং `expect("...")` স্ট্রিংয়ে সেই প্রমাণটি লিখুন (যেমন: "checked non-empty above")।
// ২. `expect(&format!(...))` লেখার চেয়ে `unwrap_or_else(|e| panic!("...: {}", e))` ভালো,
//    কারণ `expect(&format!(...))` সফল কেসেও String অ্যালোকেট করে (Performance Pitfall)!
// ৩. `.unwrap_unchecked()` একটি `unsafe` মেথড; `None`/`Err` হলে সরাসরি Undefined Behavior হয়।
