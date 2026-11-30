//! # Error Propagation - `?`, Combinators, এবং Iterator/Concurrency-তে এরর প্রোপাগেশন
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! বাস্তব জগতে কেবল একটি ফাংশন থেকে `?` দিয়ে এরর ফেরত দেওয়াই শেষ কথা নয়। আপনাকে প্রায়ই
//! **একটি লিস্ট বা ইটারেটর (`Vec<Result<T, E>>`)**, **Nested Futures/Closures**, অথবা
//! **মাল্টি-থ্রেডেড ওয়ার্কার** থেকে এরর উপরের লেয়ারে প্রোপাগেট করতে হবে।
//!
//! ## Core Concepts:
//! 1. **`collect::<Result<Vec<T>, E>>()`**: `FromIterator` ট্রেইটের মাধ্যমে ইটারেটরের প্রথম `Err`
//!    পাওয়া মাত্রই শর্ট-সার্কিট করে এবং সব সফল হলে `Ok(Vec<T>)` দেয়!
//! 2. **Partitioning (`partition(Result::is_ok)`)**: যখন আংশিক সফলতা (Partial Success) গ্রহণযোগ্য,
//!    অর্থাৎ প্রথম এররে থেমে না গিয়ে সব সফল আইটেম ও সব এরর আলাদাভাবে সংগ্রহ করা দরকার।
//! 3. **Cross-Thread Propagation**: `std::thread::spawn`-এর `JoinHandle` থেকে রিটার্ন হওয়া `Result` হ্যান্ডেল করা।

use std::num::ParseIntError;
use std::thread;

/// কৌশল ১: Fail-Fast (Short-circuiting) প্রোপাগেশন।
/// যেকোনো একটি ইনপুট অবৈধ হলে পুরো ব্যাচ সাথে সাথেই `Err` রিটার্ন করবে।
fn parse_all_or_fail(inputs: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    inputs
        .iter()
        .map(|s| s.trim().parse::<i32>())
        .collect() // FromIterator ব্যবহার করে প্রথম Err-এ শর্ট-সার্কিট করে!
}

/// কৌশল ২: Batch Partial Success (সবগুলো প্রসেস করে সফল ও ব্যর্থ আলাদা করা)।
/// ডেটা ইনজেশন বা বাল্ক API-তে এটি অত্যন্ত দরকারি।
fn parse_batch_resilient(inputs: &[&str]) -> (Vec<i32>, Vec<(usize, String)>) {
    let mut successes = Vec::new();
    let mut failures = Vec::new();

    for (idx, &raw) in inputs.iter().enumerate() {
        match raw.trim().parse::<i32>() {
            Ok(val) => successes.push(val),
            Err(e) => failures.push((idx, format!("'{}' অবৈধ: {}", raw, e))),
        }
    }
    (successes, failures)
}

/// কৌশল ৩: `Result<Option<T>, E>` <-> `Option<Result<T, E>>` ট্রান্সপোজ (`transpose()`)।
/// `?` অপারেটর সহজে ব্যবহার করার জন্য এই রূপান্তরটি অপরিহার্য।
fn parse_optional_header(maybe_val: Option<&str>) -> Result<Option<u32>, ParseIntError> {
    maybe_val.map(|s| s.trim().parse::<u32>()).transpose()
}

/// কৌশল ৪: মাল্টি-থ্রেডেড এরর প্রোপাগেশন (Outer `JoinError` + Inner `Result`)।
fn parallel_parse_sum(chunks: Vec<Vec<String>>) -> Result<i32, String> {
    let handles: Vec<_> = chunks
        .into_iter()
        .map(|chunk| {
            thread::spawn(move || -> Result<i32, String> {
                let mut sum = 0;
                for s in chunk {
                    let n: i32 = s
                        .parse()
                        .map_err(|e| format!("থ্রেডে পার্স এরর '{}': {}", s, e))?;
                    sum += n;
                }
                Ok(sum)
            })
        })
        .collect();

    let mut total = 0;
    for handle in handles {
        // প্রথম `?` বা map_err থ্রেড প্যানিক ধরবে; দ্বিতীয়টি ভেতরের ব্যবসায়িক এরর প্রোপাগেট করবে
        let chunk_sum = handle
            .join()
            .map_err(|_| String::from("ওয়ার্কার থ্রেড প্যানিক করেছে!"))??;
        total += chunk_sum;
    }
    Ok(total)
}

fn main() {
    println!("=== Error Propagation Patterns ডেমো ===");

    // ১. Short-circuit collect
    println!("সব বৈধ: {:?}", parse_all_or_fail(&["10", " 20 ", "30"]));
    println!("একটি অবৈধ: {:?}", parse_all_or_fail(&["10", "abc", "30"]));

    // ২. Resilient batch processing
    let (ok_vals, errs) = parse_batch_resilient(&["10", "bad", "25", "xyz"]);
    println!("আংশিক সফল: {:?}, ব্যর্থ: {:?}", ok_vals, errs);

    // ৩. transpose() ব্যবহার
    println!("Header None => {:?}", parse_optional_header(None));
    println!("Header Some('42') => {:?}", parse_optional_header(Some("42")));
    println!("Header Some('err') => {:?}", parse_optional_header(Some("err")));

    // ৪. Multi-threaded error propagation
    let res = parallel_parse_sum(vec![
        vec!["1".into(), "2".into()],
        vec!["3".into(), "4".into()],
    ]);
    println!("মাল্টি-থ্রেড যোগফল: {:?}", res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_short_circuit() {
        assert_eq!(parse_all_or_fail(&["1", "2", "3"]), Ok(vec![1, 2, 3]));
        assert!(parse_all_or_fail(&["1", "bad", "3"]).is_err());
    }

    #[test]
    fn test_transpose() {
        assert_eq!(parse_optional_header(None), Ok(None));
        assert_eq!(parse_optional_header(Some("99")), Ok(Some(99)));
        assert!(parse_optional_header(Some("abc")).is_err());
    }

    #[test]
    fn test_parallel_parse_sum() {
        let ok = parallel_parse_sum(vec![vec!["10".into()], vec!["20".into()]]);
        assert_eq!(ok, Ok(30));

        let err = parallel_parse_sum(vec![vec!["10".into()], vec!["bad".into()]]);
        assert!(err.is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `.collect::<Result<Vec<_>, _>>()` অত্যন্ত পাইথনিক/ফাংশনাল এবং O(N) টাইমে প্রথম এরর পেলেই
//    বাকি ইটারেশন বন্ধ করে দেয় (শর্ট-সার্কিট), ফলে অযথা কাজ হয় না।
// ২. `Option<Result<T, E>>` থেকে `Result<Option<T>, E>` পেতে `.transpose()` জানেন কি না তা প্রায়ই
//    কোডিং ইন্টারভিউতে কাজে আসে।
// ৩. ক্লোজারের ভেতরে `?` ব্যবহার করলে সেটি কেবল ক্লোজার থেকেই রিটার্ন করে, বাইরের ফাংশন থেকে নয়!
//    বাইরের ফাংশন থেকে বের হতে হলে `for` লুপ ব্যবহার করুন অথবা `try_for_each` / `collect` ব্যবহার করুন।
