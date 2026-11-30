//! # `match` Error Handling - প্যাটার্ন ম্যাচিং ও এক্সহস্টিভ এরর হ্যান্ডলিং
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Rust-এর `match` এক্সপ্রেশন **Exhaustive** (সম্পূর্ণ)—অর্থাৎ সম্ভাব্য প্রতিটি এরর ভ্যারিয়েন্ট
//! হ্যান্ডেল না করলে কোড কম্পাইলই হবে না। ফাইল I/O বা নেটওয়ার্ক এররের ক্ষেত্রে কেবল ব্যর্থ হয়েছে
//! বললেই চলে না; ত্রুটির ধরন (`NotFound` vs `PermissionDenied` vs `TimedOut`) বুঝে আলাদা রিকভারি
//! স্ট্র্যাটেজি (যেমন ফাইল তৈরি করা বনাম Retry করা) নিতে হয়।
//!
//! ## Core Concepts:
//! 1. **Nested `match` ও `ErrorKind`**: `std::io::Error`-এর ভেতর `err.kind()` ম্যাচ করে গ্র্যানুলার সিদ্ধান্ত নেওয়া।
//! 2. **Match Guards (`if` condition)**: নির্দিষ্ট কন্ডিশন অনুযায়ী এরর ফিল্টার করা (যেমন retry count)।
//! 3. **`if let` ও `let-else`**: যখন কেবল একটি নির্দিষ্ট প্যাটার্ন হ্যান্ডেল করা দরকার।

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;

/// একটি কনফিগ ফাইল পড়ার চেষ্টা করে; ফাইল না থাকলে স্বয়ংক্রিয়ভাবে ডিফল্ট কনফিগ তৈরি করে।
/// কিন্তু PermissionDenied বা অন্য গুরুতর ত্রুটি হলে ব্যর্থতা ফেরত দেয়।
fn load_or_create_config(path: &Path) -> Result<String, io::Error> {
    match File::open(path) {
        Ok(mut file) => {
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            Ok(contents)
        }
        Err(error) => match error.kind() {
            // ফাইল অনুপস্থিত থাকলে সেটি রিকভারেবল—নতুন ফাইল তৈরি করে ডিফল্ট লিখি
            ErrorKind::NotFound => {
                let default_cfg = "mode=production\nmax_connections=100\n";
                let mut new_file = File::create(path)?;
                new_file.write_all(default_cfg.as_bytes())?;
                Ok(default_cfg.to_string())
            }
            // অনুমতি না থাকলে বা ডিরেক্টরি হলে রিকভার করা যাবে না
            ErrorKind::PermissionDenied => Err(io::Error::new(
                ErrorKind::PermissionDenied,
                format!("কনফিগ ফাইল '{:?}' পড়ার অনুমতি নেই", path),
            )),
            // অন্যান্য অপ্রত্যাশিত I/O ত্রুটি সরাসরি ফরওয়ার্ড
            other_kind => Err(io::Error::new(
                other_kind,
                format!("অপ্রত্যাশিত I/O ত্রুটি: {}", error),
            )),
        },
    }
}

/// নেটওয়ার্ক ত্রুটি সিমুলেশন: Match Guards ব্যবহার করে Retry সিদ্ধান্ত নেওয়া।
#[derive(Debug, PartialEq)]
enum NetworkError {
    Timeout { attempt: u8 },
    RateLimited { retry_after_sec: u64 },
    Unauthorized,
}

fn decide_retry_action(res: Result<&str, NetworkError>) -> String {
    match res {
        Ok(payload) => format!("সফল পেলোড: {}", payload),
        // Match guard: ৩ বারের কম হলে কেবল retry করবো
        Err(NetworkError::Timeout { attempt }) if attempt < 3 => {
            format!("টাইমআউট (চেষ্টা #{}) -> আবার চেষ্টা (Retry) করা হচ্ছে", attempt)
        }
        Err(NetworkError::Timeout { attempt }) => {
            format!("টাইমআউট (চেষ্টা #{}) -> সর্বোচ্চ সীমা অতিক্রান্ত, ব্যর্থ ঘোষণা", attempt)
        }
        Err(NetworkError::RateLimited { retry_after_sec }) => {
            format!("রেট লিমিট! {} সেকেন্ড অপেক্ষা (Backoff) করতে হবে", retry_after_sec)
        }
        Err(NetworkError::Unauthorized) => {
            String::from("অনুমতি নেই (401) -> আর Retry না করে টোকেন রিফ্রেশ করুন")
        }
    }
}

/// `let-else` স্টেটমেন্ট (Rust 1.65+): Early Return-এর জন্য অত্যন্ত ক্লিন সিনট্যাক্স।
fn extract_port(config_line: &str) -> Result<u16, String> {
    let Some((key, value)) = config_line.split_once('=') else {
        return Err(format!("অবৈধ ফরম্যাট (সমান চিহ্ন অনুপস্থিত): '{}'", config_line));
    };
    if key.trim() != "port" {
        return Err(format!("প্রত্যাশিত কী 'port', পাওয়া গেছে '{}'", key));
    }
    value
        .trim()
        .parse::<u16>()
        .map_err(|_| format!("অবৈধ পোর্ট সংখ্যা: '{}'", value))
}

fn main() {
    println!("=== match ও Pattern-based Error Handling ডেমো ===");

    // ১. টেম্পোরারি ফাইল পাথে load_or_create_config পরীক্ষা
    let temp_path = std::env::temp_dir().join("rust_faang_demo_cfg.txt");
    let _ = fs::remove_file(&temp_path); // পরিষ্কার শুরু

    match load_or_create_config(&temp_path) {
        Ok(cfg) => println!("প্রথম কল (তৈরি হয়েছে):\n{}", cfg.trim()),
        Err(e) => println!("ত্রুটি: {}", e),
    }
    match load_or_create_config(&temp_path) {
        Ok(cfg) => println!("দ্বিতীয় কল (বিদ্যমান ফাইল পড়া):\n{}", cfg.trim()),
        Err(e) => println!("ত্রুটি: {}", e),
    }
    let _ = fs::remove_file(&temp_path);

    // ২. Match Guards দিয়ে নেটওয়ার্ক এরর হ্যান্ডলিং
    println!("{}", decide_retry_action(Err(NetworkError::Timeout { attempt: 2 })));
    println!("{}", decide_retry_action(Err(NetworkError::Timeout { attempt: 3 })));
    println!("{}", decide_retry_action(Err(NetworkError::Unauthorized)));

    // ৩. let-else ব্যবহার
    println!("পোর্ট পার্সিং: {:?}", extract_port("port = 8080"));
    println!("পোর্ট ত্রুটি: {:?}", extract_port("invalid_line"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_decisions() {
        assert!(decide_retry_action(Err(NetworkError::Timeout { attempt: 1 })).contains("Retry"));
        assert!(decide_retry_action(Err(NetworkError::Timeout { attempt: 3 })).contains("ব্যর্থ"));
        assert!(decide_retry_action(Err(NetworkError::RateLimited { retry_after_sec: 5 }))
            .contains("Backoff"));
    }

    #[test]
    fn test_extract_port_let_else() {
        assert_eq!(extract_port("port=443"), Ok(443));
        assert!(extract_port("host=localhost").is_err());
        assert!(extract_port("broken").is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কখনোই `_ => ...` ওয়াইল্ডকার্ড দিয়ে সব এরর অন্ধভাবে গ্রাস করবেন না, কারণ ভবিষ্যতে enum-এ
//    নতুন error variant যোগ হলে কম্পাইলার আপনাকে সতর্ক করতে পারবে না!
// ২. ডিপলি নেস্টেড `match` এড়াতে `let ... else { return Err(...); };` এবং `?` অপারেটর ব্যবহার করুন।
// ৩. ইন্টারভিউতে Retry logic ডিজাইন করার সময় সবসময় Transient errors (Timeout, 503) এবং
//    Permanent errors (400, 401, 404)-কে `match` দিয়ে আলাদা করুন।
