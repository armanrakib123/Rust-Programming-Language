//! # Topic: Mutable Borrowing (মিউটেবল বা এক্সক্লুসিভ বরোয়িং — `&mut T`)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - In-place algorithms (যেমন In-place Reverse, QuickSort, Two-pointer Array Partitioning)
//!   লিখতে হলে caller-এর ডেটার ownership না নিয়েও তা modify করার ক্ষমতা দরকার।
//! - `&mut T` হলো **Exclusive Reference**: যখন একটি `&mut T` জীবিত থাকে, তখন ওই ডেটার
//!   আর কোনো reference (না mutable, না immutable) থাকতে পারে না।
//!
//! ## Core Concepts:
//! - মূল ভেরিয়েবলটিকে অবশ্যই `let mut` হিসেবে declare করতে হবে।
//! - Dereference operator `*` ব্যবহার করে value পরিবর্তন করা (`*r += 1;`)।
//! - In-place mutation: O(1) extra space-এ বড় ডেটা পরিবর্তন।

/// In-place array reverse (`&mut [i32]` ব্যবহার করে — O(N) time, O(1) space)।
pub fn reverse_in_place(slice: &mut [i32]) {
    let mut left = 0;
    let mut right = slice.len();
    while left < right {
        right -= 1;
        if left < right {
            slice.swap(left, right);
        }
        left += 1;
    }
}

/// `&mut String` নিয়ে স্ট্রিং-এর শেষে whitespace পরিষ্কার করে ও suffix যোগ করে।
pub fn normalize_and_tag(text: &mut String, tag: &str) {
    let trimmed = text.trim().to_string();
    *text = trimmed; // `*text` দিয়ে পুরো String replace করা হলো
    text.push_str(" [");
    text.push_str(tag);
    text.push(']');
}

fn main() {
    let mut nums = vec![1, 2, 3, 4, 5];
    println!("Before reverse: {:?}", nums);
    reverse_in_place(&mut nums);
    println!("After reverse:  {:?}", nums);

    let mut log_msg = String::from("   Disk usage critical   ");
    normalize_and_tag(&mut log_msg, "PROD");
    println!("Normalized log: {}", log_msg);

    // Scalar-এ `*` dereference ব্যবহার
    let mut counter = 10;
    let r = &mut counter;
    *r += 5;
    println!("Counter after *r += 5: {}", counter);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse_in_place() {
        let mut empty: Vec<i32> = vec![];
        reverse_in_place(&mut empty);
        assert_eq!(empty, vec![]);

        let mut odd = vec![1, 2, 3, 4, 5];
        reverse_in_place(&mut odd);
        assert_eq!(odd, vec![5, 4, 3, 2, 1]);

        let mut even = vec![10, 20];
        reverse_in_place(&mut even);
        assert_eq!(even, vec![20, 10]);
    }

    #[test]
    fn test_normalize_and_tag() {
        let mut s = String::from("  hello  ");
        normalize_and_tag(&mut s, "OK");
        assert_eq!(s, "hello [OK]");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Exclusive Access = No Data Races: `&mut T` যেহেতু একমাত্র অ্যাক্সেস নিশ্চিত করে,
//    তাই কোনো ডেটা এক থ্রেড modify করার সময় অন্য কেউ পড়তে পারে না — এটাই Rust-এ
//    compile-time-এ Data Race অসম্ভব করার মূল রহস্য।
// 2. Reborrowing: একটি `&mut` ভেরিয়েবলকে অন্য ফাংশনে পাস করলে Rust implicit reborrow
//    (`&mut *r`) করে, ফলে মূল `r` move না হয়েও পরবর্তী লাইনে ব্যবহার করা যায়!
