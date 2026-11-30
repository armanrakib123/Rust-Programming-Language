//! # Topic: `if let` Expressions (`if let` এক্সপ্রেশন)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - যখন আপনি কেবল একটি নির্দিষ্ট enum variant (যেমন `Some(v)` বা `Ok(data)`) নিয়ে কাজ
//!   করতে চান এবং বাকি সব case উপেক্ষা করতে চান, তখন পুরো `match` লিখে `_ => ()` দেওয়ার
//!   চেয়ে `if let` অনেক বেশি সংক্ষিপ্ত ও idiomatic।
//!
//! ## Core Concepts:
//! - `if let Pattern = expr { ... } else { ... }`
//! - `if let` মূলত ১-arm `match` + `_ => {}`-এর syntactic sugar।
//! - Rust 1.64+ / 2024 edition-এ `if let` chaining (`let-chains`) আরও সহজ হচ্ছে, তবে
//!   বর্তমান stable Rust-এ nested `if let` বা tuple `match` ব্যবহার করা হয়।

#[derive(Debug)]
pub enum CacheEntry {
    Hit { value: String, ttl_secs: u64 },
    Miss,
    Expired,
}

/// কেবল Cache Hit হলে এবং TTL > 0 হলে মান প্রিন্ট ও রিটার্ন করে।
pub fn get_fresh_cache(entry: &CacheEntry) -> Option<&str> {
    if let CacheEntry::Hit { value, ttl_secs } = entry {
        if *ttl_secs > 0 {
            return Some(value.as_str());
        }
    }
    None
}

/// Configuration map (tuple slice) থেকে key খুঁজে parse করে।
pub fn parse_timeout(raw: Option<&str>) -> u64 {
    // `if let` সহ `else` ব্লক ব্যবহার করে default মান সেট করা
    if let Some(s) = raw {
        if let Ok(parsed) = s.trim().parse::<u64>() {
            return parsed;
        }
    }
    30 // default timeout
}

fn main() {
    let e1 = CacheEntry::Hit {
        value: String::from("user_profile_json"),
        ttl_secs: 120,
    };
    let e2 = CacheEntry::Miss;

    if let Some(val) = get_fresh_cache(&e1) {
        println!("Cache থেকে পাওয়া গেল: {}", val);
    } else {
        println!("Cache পাওয়া যায়নি");
    }

    // Ignore case with `if let`
    if let Some(val) = get_fresh_cache(&e2) {
        println!("Unexpected: {}", val);
    }

    println!("Parsed timeout ('45'): {}", parse_timeout(Some(" 45 ")));
    println!("Parsed timeout (invalid): {}", parse_timeout(Some("abc")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_fresh_cache() {
        let valid = CacheEntry::Hit {
            value: "ok".into(),
            ttl_secs: 10,
        };
        let stale = CacheEntry::Hit {
            value: "old".into(),
            ttl_secs: 0,
        };
        assert_eq!(get_fresh_cache(&valid), Some("ok"));
        assert_eq!(get_fresh_cache(&stale), None);
        assert_eq!(get_fresh_cache(&CacheEntry::Expired), None);
    }

    #[test]
    fn test_parse_timeout() {
        assert_eq!(parse_timeout(Some("60")), 60);
        assert_eq!(parse_timeout(Some("bad")), 30);
        assert_eq!(parse_timeout(None), 30);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Exhaustiveness Trade-off: `if let` compiler-এর exhaustiveness checking বাদ দেয়।
//    তাই যদি আপনার সব variant হ্যান্ডেল করা জরুরি হয়, `if let` ব্যবহার না করে `match` ব্যবহার করুন।
// 2. Syntax Order: লক্ষ্য করুন `if let Pattern = Expression` — ডানপাশে expression ও বামপাশে
//    pattern থাকে (`=` হলো pattern binding, `==` comparison নয়!)।
// 3. `let-else` vs `if let`: যদি pattern না মিললে ফাংশন থেকে বেরিয়ে আসতে (early return)
//    চান, তাহলে `if let`-এর চেয়ে `let ... else` অনেক বেশি ফ্ল্যাট কোড দেয়।
