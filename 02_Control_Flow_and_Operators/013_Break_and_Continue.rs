//! # Topic: `break` and `continue` (`break` ও `continue` নিয়ন্ত্রণ প্রবাহ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Search algorithm-এ target পাওয়া মাত্র `break` করলে অপ্রয়োজনীয় iteration বাঁচে।
//! - Log parsing বা stream filtering-এ invalid/comment লাইন skip করতে `continue` ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! - `continue`: বর্তমান iteration-এর বাকি অংশ স্কিপ করে পরবর্তী iteration-এ যায়।
//! - `break`: বর্তমান লুপ সম্পূর্ণভাবে থামিয়ে লুপের বাইরে বেরিয়ে আসে।
//! - `break value`: কেবল `loop` এক্সপ্রেশনের সাথে ব্যবহার করা যায় (কোনো `for`/`while`-এ নয়)।

/// Log লাইনগুলো প্রসেস করে: খালি বা `#` কমেন্ট লাইন skip (`continue`) করে
/// এবং `"FATAL"` পেলে প্রসেসিং থামিয়ে (`break`) দেয়।
pub fn process_logs(lines: &[&str]) -> Vec<String> {
    let mut processed = Vec::new();

    for &line in lines {
        let trimmed = line.trim();

        // খালি লাইন বা কমেন্ট লাইন স্কিপ করা (`continue`)
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Critical error পেলে প্রসেসিং বন্ধ করা (`break`)
        if trimmed.starts_with("FATAL") {
            processed.push(format!("ABORTED_ON: {}", trimmed));
            break;
        }

        processed.push(trimmed.to_string());
    }

    processed
}

/// প্রথম এমন জোড়া সংখ্যা খুঁজে বের করে যাদের গুণফল `min_product`-এর চেয়ে বড়,
/// `loop` থেকে `break Some(...)` ব্যবহার করে।
pub fn find_first_threshold(nums: &[i32], threshold: i32) -> Option<(usize, i32)> {
    let mut idx = 0;
    loop {
        if idx >= nums.len() {
            break None;
        }
        if nums[idx] <= 0 {
            idx += 1;
            continue; // `while` বা `loop`-এ `continue`-এর আগে অবশ্যই index বাড়াতে হবে!
        }
        if nums[idx] >= threshold {
            break Some((idx, nums[idx]));
        }
        idx += 1;
    }
}

fn main() {
    let logs = [
        "# System startup log",
        "   ",
        "INFO: Server started on 8080",
        "WARN: High memory usage",
        "FATAL: Disk full",
        "INFO: Should not be reached",
    ];

    let output = process_logs(&logs);
    println!("Processed logs: {:?}", output);

    let nums = [-10, 0, 5, 12, 30];
    println!("First >= 10: {:?}", find_first_threshold(&nums, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_logs() {
        let logs = ["# comment", "", "INFO: ok", "FATAL: crash", "INFO: after"];
        let res = process_logs(&logs);
        assert_eq!(res, vec!["INFO: ok", "ABORTED_ON: FATAL: crash"]);
    }

    #[test]
    fn test_find_first_threshold() {
        assert_eq!(find_first_threshold(&[-5, -1, 0, 15, 20], 10), Some((3, 15)));
        assert_eq!(find_first_threshold(&[1, 2, 3], 10), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Infinite Loop Trap with `continue`: `while` বা `loop`-এ `continue` করার আগে
//    লুপ কাউন্টার (`idx += 1`) আপডেট করতে ভুলে গেলে infinite loop তৈরি হয়!
// 2. Iterator Alternatives: অনেক সময় `continue` + `break`-এর চেয়ে `.filter()` + `.take_while()`
//    বেশি declarative ও concise হয়; তবে early side-effects বা complex state-এ `for` ভালো।
// 3. `break` Scope: সাধারণ `break` কেবল সবচেয়ে ভেতরের (innermost) লুপটি ভাঙে; বাইরের লুপ
//    ভাঙতে হলে loop label ব্যবহার করতে হয়।
