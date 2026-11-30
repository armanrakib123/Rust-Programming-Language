//! # Topic: Pattern Matching Basics (প্যাটার্ন ম্যাচিং-এর মৌলিক বিষয়)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ Pattern Matching শুধু `match`-এ নয়, `let`, function parameters, `for`,
//!   `if let`, এবং `while let`—সর্বত্রই কাজ করে (Irrefutable vs Refutable patterns)।
//! - Struct, Tuple, Enum, এবং Slice destructuring কোডকে অনেক সংক্ষিপ্ত ও bug-free করে।
//!
//! ## Core Concepts:
//! - Destructuring: Tuples, Structs, Enums, Slices (`[first, .., last]`)
//! - Ignoring values: `_`, `..` (remaining fields/elements)
//! - `@` bindings: কোনো মানকে একই সাথে test/range match ও variable-এ bind করা (`id @ 100..=199`)

#[derive(Debug)]
pub struct Request {
    pub id: u64,
    pub path: String,
    pub retries: u8,
}

/// Struct ও `@` binding ব্যবহার করে request বিশ্লেষণ করে।
pub fn inspect_request(req: &Request) -> String {
    match req {
        // `..` দিয়ে অপ্রয়োজনীয় ফিল্ডগুলো ignore করা যায়
        Request { id: id @ 1..=99, .. } => {
            format!("Priority internal request #{}", id)
        }
        Request {
            id,
            path,
            retries: r @ 3..=u8::MAX,
        } => {
            format!("High retry alert! id={}, path={}, retries={}", id, path, r)
        }
        Request { id, path, .. } => {
            format!("Normal request #{}: {}", id, path)
        }
    }
}

/// Slice pattern matching দিয়ে অ্যারেকে head, middle এবং tail হিসেবে বিশ্লেষণ।
pub fn describe_slice(slice: &[i32]) -> String {
    match slice {
        [] => String::from("খালি স্লাইস"),
        [only] => format!("মাত্র একটি উপাদান: {}", only),
        [first, second] => format!("দুইটি উপাদান: {}, {}", first, second),
        // `..` মাঝের যেকোনো সংখ্যক উপাদান ম্যাচ করে
        [first, .., last] => format!("প্রথম: {}, শেষ: {} (মোট {})", first, last, slice.len()),
    }
}

/// Function parameter-এও pattern destructuring কাজ করে (irrefutable pattern)।
pub fn manhattan_distance((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> i32 {
    (x1 - x2).abs() + (y1 - y2).abs()
}

fn main() {
    let req1 = Request {
        id: 42,
        path: "/health".into(),
        retries: 0,
    };
    let req2 = Request {
        id: 500,
        path: "/checkout".into(),
        retries: 4,
    };

    println!("{}", inspect_request(&req1));
    println!("{}", inspect_request(&req2));

    println!("{}", describe_slice(&[]));
    println!("{}", describe_slice(&[99]));
    println!("{}", describe_slice(&[1, 2, 3, 4, 5]));

    println!("Manhattan distance: {}", manhattan_distance((1, 2), (4, 6)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slice_patterns() {
        assert_eq!(describe_slice(&[]), "খালি স্লাইস");
        assert_eq!(describe_slice(&[7]), "মাত্র একটি উপাদান: 7");
        assert!(describe_slice(&[10, 20, 30]).contains("প্রথম: 10, শেষ: 30"));
    }

    #[test]
    fn test_manhattan_distance() {
        assert_eq!(manhattan_distance((0, 0), (-3, 4)), 7);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Refutable vs Irrefutable: `let Some(x) = opt;` compile হবে না কারণ `let` কেবল
//    irrefutable pattern নেয় (যা সবসময় মেলে); `None` হ্যান্ডেল করতে `if let` বা `let-else` লাগে।
// 2. `@` Binding Power: রেঞ্জ ম্যাচের পর ভ্যালুটা কী ছিল তা জানতে `val @ 10..=20` ব্যবহার
//    করুন — এতে দুবার condition লিখতে হয় না।
// 3. Slice Patterns: Dynamic programming বা parser লেখার সময় `[head, tail @ ..]` প্যাটার্ন
//    অত্যন্ত পরিষ্কার recursive কোড লিখতে সাহায্য করে।
