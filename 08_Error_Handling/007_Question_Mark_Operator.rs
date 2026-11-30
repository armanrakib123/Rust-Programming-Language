//! # Question Mark Operator (`?`) - এরর প্রোপাগেশনের স্বয়ংক্রিয় যাদু
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! আগে Rust-এ `try!` ম্যাক্রো ব্যবহার করে প্রতিটি `Result` স্টেপে `match` লিখতে হতো, যা কোডকে
//! অত্যন্ত দীর্ঘ (boilerplate-heavy) করে তুলত। `?` অপারেটর সেই জটিলতা দূর করে এবং একই সাথে
//! গোপনে `From::from()` কল করে এক ত্রুটি টাইপকে আরেক ত্রুটি টাইপে স্বয়ংক্রিয়ভাবে রূপান্তর করে!
//!
//! ## Core Concepts:
//! 1. **Desugaring**: `expr?` মানে হলো:
//!    - `Ok(val)` -> `val` ফেরত দেয় ও ফাংশন চলতে থাকে।
//!    - `Err(e)` -> `return Err(From::from(e))` করে সাথে সাথে ফাংশন থেকে বেরিয়ে যায়।
//! 2. **`Option`-এ `?` ব্যবহার**: `Option<T>` রিটার্ন করা ফাংশনেও `?` কাজ করে (`None` পেলে `None` ফেরত দেয়)।
//! 3. **`main() -> Result<(), Box<dyn Error>>`**: `main` ফাংশনেও `?` ব্যবহার করা যায়।
//! 4. **`ControlFlow` / `Try` Trait**: `?` অপারেটর `std::ops::Try` ট্রেইটের ওপর ভিত্তি করে কাজ করে।

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// আমাদের নিজস্ব অ্যাপ্লিকেশন এরর টাইপ
#[derive(Debug, PartialEq)]
enum PipelineError {
    EmptyInput,
    ParseFailed(ParseIntError),
    OutOfRange(i32),
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PipelineError::EmptyInput => write!(f, "ইনপুট স্ট্রিং খালি"),
            PipelineError::ParseFailed(e) => write!(f, "সংখ্যা পার্স করতে ব্যর্থ: {}", e),
            PipelineError::OutOfRange(n) => write!(f, "মান {} গ্রহণযোগ্য সীমার (1..=100) বাইরে", n),
        }
    }
}

impl Error for PipelineError {}

/// `?` অপারেটর যাতে স্বয়ংক্রিয়ভাবে `ParseIntError`-কে `PipelineError`-এ রূপান্তর করতে পারে,
/// সেজন্য `From<ParseIntError>` ইমপ্লিমেন্ট করা হচ্ছে।
impl From<ParseIntError> for PipelineError {
    fn from(err: ParseIntError) -> Self {
        PipelineError::ParseFailed(err)
    }
}

/// একাধিক ধাপের ভ্যালিডেশন ও পার্সিং: `?` ব্যবহারের ফলে কোড সরলরেখার মতো পঠনযোগ্য থাকে।
fn process_score(raw: &str) -> Result<i32, PipelineError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PipelineError::EmptyInput);
    }

    // এখানে `?` কেবল early return-ই করছে না, বরং `From::from` দিয়ে
    // `ParseIntError`-কে `PipelineError::ParseFailed`-এ রূপান্তরও করছে!
    let score: i32 = trimmed.parse()?;

    if !(1..=100).contains(&score) {
        return Err(PipelineError::OutOfRange(score));
    }

    Ok(score * 2)
}

/// `Option`-এর ভেতরে `?` অপারেটর চেইনিং (যেমন: first line-এর প্রথম শব্দ বের করা)।
fn first_word_of_first_line(text: &str) -> Option<&str> {
    let first_line = text.lines().next()?; // খালি হলে এখানেই None রিটার্ন করবে
    let first_word = first_line.split_whitespace().next()?;
    Some(first_word)
}

/// `Result` ফাংশনের ভেতরে `Option`-কে `.ok_or(...)` দিয়ে রূপান্তর করে `?` ব্যবহার করা।
fn parse_first_score(csv_line: &str) -> Result<i32, PipelineError> {
    let first_field = csv_line
        .split(',')
        .next()
        .filter(|s| !s.trim().is_empty())
        .ok_or(PipelineError::EmptyInput)?;
    process_score(first_field)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("=== Question Mark Operator (`?`) ডেমো ===");

    // ১. বিভিন্ন ইনপুটের জন্য PipelineError পরীক্ষা
    for input in [" 85 ", "", "xyz", "150"] {
        match process_score(input) {
            Ok(val) => println!("'{}' => প্রক্রিয়াজাত স্কোর: {}", input, val),
            Err(e) => println!("'{}' => ত্রুটি: {}", input, e),
        }
    }

    // ২. Option-এ `?` ব্যবহার
    println!(
        "প্রথম শব্দ: {:?}",
        first_word_of_first_line("  Rust Systems\nSecond line")
    );
    println!("খালি টেক্সটে প্রথম শব্দ: {:?}", first_word_of_first_line("   "));

    // ৩. main ফাংশনেও `?` ব্যবহার (সফল কেস)
    let valid_csv_score = parse_first_score("40, 50, 60")?;
    println!("CSV-এর প্রথম প্রক্রিয়াজাত স্কোর: {}", valid_csv_score);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_score() {
        assert_eq!(process_score("50"), Ok(100));
        assert_eq!(process_score("  "), Err(PipelineError::EmptyInput));
        assert_eq!(process_score("101"), Err(PipelineError::OutOfRange(101)));
        assert!(matches!(process_score("abc"), Err(PipelineError::ParseFailed(_))));
    }

    #[test]
    fn test_option_question_mark() {
        assert_eq!(first_word_of_first_line("hello world"), Some("hello"));
        assert_eq!(first_word_of_first_line(""), None);
    }

    #[test]
    fn test_csv_first_score() {
        assert_eq!(parse_first_score("25,30"), Ok(50));
        assert_eq!(parse_first_score(""), Err(PipelineError::EmptyInput));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. একই ফাংশনে `Result` এবং `Option` মিক্স করে সরাসরি `?` ব্যবহার করা যায় না! `Option`-কে
//    `.ok_or(err)` বা `.ok_or_else(|| ...)` দিয়ে আগে `Result` বানাতে হবে, অথবা `Result`-কে `.ok()` দিয়ে `Option`।
// ২. ইন্টারভিউতে যদি জিজ্ঞাসা করা হয়: "`?` কি শুধুই `Err` রিটার্ন করে?"
//    উত্তর: না, এটি `From::from(e)` কল করে Automatic Error Type Conversion করে।
// ৩. `?` এর আগে যদি কোনো ক্লিনআপ বা রোলব্যাক দরকার হয়, তবে `Drop` trait অথবা intermediate variable
//    ব্যবহার করুন, কারণ `?` সাথে সাথেই ফাংশন থেকে বেরিয়ে যায়।
