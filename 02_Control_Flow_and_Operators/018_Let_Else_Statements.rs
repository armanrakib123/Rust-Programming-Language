//! # Topic: `let-else` Statements (`let-else` স্টেটমেন্ট — Rust 1.65+)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Production Rust-এ "rightward drift" (একটার পর একটা `if let` বা `match` নেস্টিং)
//!   দূর করার জন্য `let ... else` আধুনিক ও সবচেয়ে clean উপায়।
//! - Happy-path variable-টি সরাসরি outer scope-এ bind হয়, আর failure হলে `else` ব্লক
//!   অবশ্যই diverge করে (`return`, `break`, `continue`, অথবা `panic!`)।
//!
//! ## Core Concepts:
//! - Syntax: `let Pattern = expr else { diverging_block };`
//! - `else` ব্লকের টাইপ অবশ্যই `!` (Never type) হতে হবে — অর্থাৎ সাধারণভাবে শেষ হতে পারবে না।

/// Query string থেকে `"key=value"` পার্স করে (দুই ধাপের `let-else` দিয়ে ফ্ল্যাট কোড)।
pub fn parse_key_value_port(input: &str) -> Result<(&str, u16), String> {
    // ধাপ ১: '=' দিয়ে ভাগ করা না গেলে সাথে সাথে Err রিটার্ন
    let Some((key, raw_val)) = input.split_once('=') else {
        return Err(format!("অবৈধ ফরম্যাট (expecting key=val): '{}'", input));
    };

    let key = key.trim();
    if key.is_empty() {
        return Err(String::from("Key খালি হতে পারবে না"));
    }

    // ধাপ ২: সংখ্যা হিসেবে parse না হলে সাথে সাথে Err রিটার্ন
    let Ok(port) = raw_val.trim().parse::<u16>() else {
        return Err(format!("অবৈধ port সংখ্যা: '{}'", raw_val));
    };

    // এখানে `key` ও `port` সম্পূর্ণভাবে outer scope-এ উপলব্ধ!
    Ok((key, port))
}

/// Loop-এর ভেতরে `let-else` সহ `continue` ব্যবহার করে কেবল বৈধ সংখ্যা যোগ করা।
pub fn sum_valid_numbers(tokens: &[&str]) -> i32 {
    let mut sum = 0;
    for &tok in tokens {
        let Ok(num) = tok.trim().parse::<i32>() else {
            // `continue` একটি diverging statement (`!` type), তাই `else`-এ বৈধ!
            continue;
        };
        sum += num;
    }
    sum
}

fn main() {
    match parse_key_value_port("server_port = 8080") {
        Ok((k, p)) => println!("Parsed => key: {}, port: {}", k, p),
        Err(e) => println!("Error: {}", e),
    }

    println!("Invalid input => {:?}", parse_key_value_port("invalid_line"));

    let mixed = ["10", "abc", "25", "-5", "foo"];
    println!("Sum of valid numbers: {}", sum_valid_numbers(&mixed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_key_value_port() {
        assert_eq!(parse_key_value_port("port=443"), Ok(("port", 443)));
        assert!(parse_key_value_port("no_equals").is_err());
        assert!(parse_key_value_port("=80").is_err());
        assert!(parse_key_value_port("port=abc").is_err());
    }

    #[test]
    fn test_sum_valid_numbers() {
        assert_eq!(sum_valid_numbers(&["1", "x", "2", "3"]), 6);
        assert_eq!(sum_valid_numbers(&["nope"]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Diverging Requirement: `let Some(x) = opt else { x = 0; };` এটি compile হবে না!
//    `else` ব্লক অবশ্যই `return`, `break`, `continue`, বা `panic!` দিয়ে বের হতে হবে।
//    Fallback ভ্যালু দিতে চাইলে `.unwrap_or(0)` বা `if let` ব্যবহার করুন।
// 2. Readability Win: Deeply nested `match` থেকে `let-else` ব্যবহার করলে happy path
//    বাম পাশের indentation-এ থাকে, যা Google Rust Style Guide-এ খুবই প্রশংসিত।
