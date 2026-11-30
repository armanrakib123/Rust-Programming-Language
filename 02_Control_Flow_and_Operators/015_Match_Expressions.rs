//! # Topic: `match` Expressions (`match` এক্সপ্রেশন ও Exhaustiveness)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর অন্যতম শক্তিশালী ফিচার হলো `match`। এটি compile-time-এ **Exhaustiveness**
//!   নিশ্চিত করে — অর্থাৎ আপনি কোনো সম্ভাব্য case ভুলে গেলে কোড compile-ই হবে না!
//! - State machine, AST/Parser, Protocol handler, এবং Error handling-এর মেরুদণ্ড হলো `match`।
//!
//! ## Core Concepts:
//! - Exhaustive matching (সব সম্ভাব্য মান কভার করতে হবে)
//! - Multiple patterns (`1 | 2 | 3`), Range patterns (`10..=20`), Wildcard (`_`)
//! - `match` একটি expression, তাই এর থেকে সরাসরি ভ্যালু রিটার্ন করা যায়।

#[derive(Debug, PartialEq)]
pub enum ConnectionState {
    Disconnected,
    Connecting { attempt: u8 },
    Connected { latency_ms: u32 },
    Failed(String),
}

/// State machine transition বা status বর্ণনা করে `match` ব্যবহার করে।
pub fn describe_state(state: &ConnectionState) -> String {
    match state {
        ConnectionState::Disconnected => String::from("সার্ভার থেকে বিচ্ছিন্ন"),
        ConnectionState::Connecting { attempt: 1 } => {
            String::from("প্রথমবার সংযোগের চেষ্টা চলছে...")
        }
        ConnectionState::Connecting { attempt } => {
            format!("পুনরায় সংযোগের চেষ্টা (#{})...", attempt)
        }
        ConnectionState::Connected { latency_ms } if *latency_ms < 50 => {
            format!("সংযুক্ত (চমৎকার গতি: {}ms)", latency_ms)
        }
        ConnectionState::Connected { latency_ms } => {
            format!("সংযুক্ত (স্বাভাবিক গতি: {}ms)", latency_ms)
        }
        ConnectionState::Failed(reason) => format!("সংযোগ ব্যর্থ: {}", reason),
    }
}

/// একাধিক প্যাটার্ন ও রেঞ্জ একসাথে match করার উদাহরণ (OR pattern `|`)।
pub fn is_weekend_or_holiday(day: u8, is_public_holiday: bool) -> bool {
    match (day, is_public_holiday) {
        (_, true) => true,          // যেকোনো সরকারি ছুটির দিন
        (6 | 7, false) => true,     // শনিবার (6) বা রবিবার (7)
        (1..=5, false) => false,    // কর্মদিবস
        _ => false,                 // অবৈধ day সংখ্যা
    }
}

fn main() {
    let states = [
        ConnectionState::Disconnected,
        ConnectionState::Connecting { attempt: 1 },
        ConnectionState::Connecting { attempt: 3 },
        ConnectionState::Connected { latency_ms: 25 },
        ConnectionState::Failed(String::from("Timeout")),
    ];

    for st in &states {
        println!("{}", describe_state(st));
    }

    println!("Day 6 holiday?: {}", is_weekend_or_holiday(6, false));
    println!("Day 2 public holiday?: {}", is_weekend_or_holiday(2, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_describe_state() {
        let s = ConnectionState::Connected { latency_ms: 20 };
        assert!(describe_state(&s).contains("চমৎকার"));
    }

    #[test]
    fn test_weekend_or_holiday() {
        assert!(is_weekend_or_holiday(6, false));
        assert!(is_weekend_or_holiday(3, true));
        assert!(!is_weekend_or_holiday(3, false));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Avoid Overusing `_`: Enum-এ `match` করার সময় `_ => ...` ব্যবহার করলে ভবিষ্যতে নতুন
//    variant যোগ করলে compiler warning দেবে না। তাই সম্ভব হলে সব variant explicitly লিখুন।
// 2. Arm Order Matters: `match` ওপর থেকে নিচে প্রথম যে pattern মেলে সেটি execute করে।
//    তাই specific pattern (যেমন `attempt: 1`) সবসময় general pattern (`attempt`)-এর আগে রাখুন।
// 3. Ownership in `match`: `match state` করলে non-Copy ডাটা move হয়ে যেতে পারে;
//    অক্ষত রাখতে `match &state` (reference-এ match) ব্যবহার করুন।
