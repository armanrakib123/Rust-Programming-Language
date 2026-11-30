//! # Topic: `loop` Expressions (`loop` এক্সপ্রেশন)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Event loops, retry mechanisms with exponential backoff, এবং producer-consumer
//!   workers-এ unconditional `loop` ব্যবহার হয়।
//! - Rust-এর `loop` একটি expression: `break value;` ব্যবহার করে loop থেকে সরাসরি
//!   ফলাফল রিটার্ন করা যায়।
//!
//! ## Core Concepts:
//! - `loop { ... }` (Infinite loop until `break` or `return`)
//! - `break expr;` দিয়ে value রিটার্ন করা
//! - Compiler dataflow analysis: `while true`-এর চেয়ে `loop` বেশি smart কারণ compiler জানে
//!   `loop` কেবল `break` দিয়েই শেষ হয় (ফলে uninitialized variable error হয় না)।

/// Exponential backoff সহ retry simulation: সফল হলে ভ্যালু সহ `break` করে।
pub fn retry_operation(max_attempts: u32, succeed_on_attempt: u32) -> Result<String, &'static str> {
    let mut attempt = 0;
    let mut delay_ms = 100;

    // `loop` থেকে Result রিটার্ন হচ্ছে
    let outcome = loop {
        attempt += 1;
        println!("Attempt #{} (delay {}ms)...", attempt, delay_ms);

        if attempt == succeed_on_attempt {
            break Ok(format!("{}তম চেষ্টায় সফল!", attempt));
        }

        if attempt >= max_attempts {
            break Err("সর্বোচ্চ retry সীমা অতিক্রম করেছে");
        }

        delay_ms *= 2; // পরবর্তী চেষ্টার জন্য backoff দ্বিগুণ
    };

    outcome
}

/// Collatz sequence-এর steps সংখ্যা গণনা (`loop` দিয়ে)।
pub fn collatz_steps(mut n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut steps = 0;
    loop {
        if n == 1 {
            break steps; // `break` সরাসরি `steps` রিটার্ন করে
        }
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
}

fn main() {
    match retry_operation(4, 3) {
        Ok(msg) => println!("Success: {}", msg),
        Err(e) => println!("Error: {}", e),
    }

    println!("Collatz steps for 6: {}", collatz_steps(6));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_success_and_failure() {
        assert!(retry_operation(5, 3).is_ok());
        assert!(retry_operation(2, 5).is_err());
    }

    #[test]
    fn test_collatz_steps() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8); // 6->3->10->5->16->8->4->2->1
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `loop` vs `while true`: Rust-এ কখনো `while true` লিখবেন না। Clippy-ও এর জন্য warning দেয়।
//    `loop` compiler-কে জানায় যে এটি স্বাভাবিক অবস্থায় break ছাড়া বের হবে না।
// 2. Consistent Break Types: একটি `loop` থেকে একাধিক `break val;` থাকলে সবগুলোকে
//    একই টাইপ রিটার্ন করতে হবে।
// 3. Infinite Loop Guard: Production service-এ `loop` লিখলে অবশ্যই `max_attempts`,
//    timeout, বা shutdown signal check রাখুন।
