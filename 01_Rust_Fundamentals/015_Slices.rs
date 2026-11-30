//! # 015: Slices in Rust (স্লাইস, ফ্যাট পয়েন্টার ও জিরো-কপি ভিউ)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! স্লাইস (`&[T]` এবং `&str`) হলো Rust-এর **Zero-Copy Programming**-এর প্রাণ!
//! কোনো অ্যারে, `Vec<T>`, বা `String`-এর একটি অংশ কপি না করেই আপনি `&[T]` বা `&str`
//! ধার (borrow) নিতে পারেন। এতে মেমোরি অ্যালোকেশন বাঁচে এবং API অনেক বেশি ফ্লেক্সিবল হয়
//! (একই ফাংশন Array ও Vec উভয়ের ওপর কাজ করে Deref Coercion-এর মাধ্যমে)।
//!
//! ## Memory Layout (Fat Pointer = 2 * usize = 16 bytes on 64-bit)
//! ```text
//! &[T] / &str  ==  [ ptr: *const T | len: usize ]
//! ```
//! - `ptr`: শুরুর এলিমেন্টের মেমোরি অ্যাড্রেস।
//! - `len`: স্লাইসে কতগুলো এলিমেন্ট (বা `&str`-এ কত বাইট) আছে।

use std::mem::size_of;

/// প্রথম শব্দটি রিটার্ন করে সম্পূর্ণ Zero-Copy উপায়ে (`&str` slice)।
/// যদি কোনো স্পেস না থাকে তবে পুরো স্ট্রিং স্লাইসই রিটার্ন করে।
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' {
            return &s[..i]; // `b' '` একটি ASCII 1-byte স্পেস, তাই UTF-8 boundary নিরাপদ!
        }
    }
    s
}

/// মিউটেবল স্লাইস (`&mut [i32]`): ইন-প্লেস অ্যালগরিদম (যেমন Two-Pointer Reverse)।
/// Time Complexity: O(n), Space Complexity: O(1)।
fn reverse_in_place(slice: &mut [i32]) {
    let mut left = 0;
    let mut right = slice.len();
    while left < right {
        right -= 1;
        slice.swap(left, right);
        left += 1;
    }
}

/// স্লাইডিং উইন্ডো (`.windows(k)`): একটি নির্দিষ্ট সাইজের কনজিকিউটিভ সাব-স্লাইসের সর্বোচ্চ যোগফল।
fn max_window_sum(nums: &[i32], k: usize) -> Option<i32> {
    if k == 0 || k > nums.len() {
        return None;
    }
    nums.windows(k).map(|w| w.iter().sum()).max()
}

fn main() {
    println!("Fat pointer size (&[i32]): {} bytes", size_of::<&[i32]>());
    println!("Thin pointer size (&i32) : {} bytes", size_of::<&i32>());

    let sentence = String::from("Rust zero copy slice");
    println!("First word: '{}'", first_word(&sentence));

    // একই `&mut [i32]` ফাংশন Stack Array এবং Heap Vec উভয়ের ওপর কাজ করে!
    let mut arr = [1, 2, 3, 4, 5];
    reverse_in_place(&mut arr[1..4]); // শুধু মাঝের অংশ `[2, 3, 4]` রিভার্স
    println!("Partially reversed array: {:?}", arr);

    let mut vec = vec![10, 20, 30];
    reverse_in_place(&mut vec);
    println!("Reversed vec: {:?}", vec);

    println!("Max window sum (k=2): {:?}", max_window_sum(&[2, 1, 5, 1, 3, 2], 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_word_cases() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("singleword"), "singleword");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn test_reverse_in_place() {
        let mut empty: [i32; 0] = [];
        reverse_in_place(&mut empty);
        assert_eq!(empty, []);

        let mut single = [9];
        reverse_in_place(&mut single);
        assert_eq!(single, [9]);

        let mut even = [1, 2, 3, 4];
        reverse_in_place(&mut even);
        assert_eq!(even, [4, 3, 2, 1]);
    }

    #[test]
    fn test_max_window_sum() {
        assert_eq!(max_window_sum(&[2, 1, 5, 1, 3, 2], 3), Some(9));
        assert_eq!(max_window_sum(&[1, 2], 5), None);
        assert_eq!(max_window_sum(&[1, 2], 0), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. API Design Golden Rule: ফাংশন প্যারামিটারে কখনোই `&Vec<T>` বা `&String` নেবেন না;
//    তার বদলে `&[T]` এবং `&str` নিন! কারণ `&Vec<T>` নিলে caller `[T; N]` অ্যারে বা
//    স্লাইস পাস করতে পারবে না, কিন্তু `&[T]` নিলে `Vec`, Array, ও Slice সবই পাস করা যায়।
// 2. UTF-8 Slicing Panic: `&bangla_str[0..1]` করলে প্রোগ্রাম PANIC করবে যদি বাইট ইনডেক্সটি
//    একটি মাল্টি-বাইট UTF-8 ক্যারেক্টারের মাঝখানে পড়ে! সর্বদা `.chars()` বা `.get(..)` ব্যবহার করুন।
// 3. Fat Pointer: `size_of::<&[u8]>()` হলো ১৬ বাইট (64-bit OS), কিন্তু `size_of::<&[u8; 10]>()`
//    হলো ৮ বাইট কারণ `[u8; 10]`-এর দৈর্ঘ্য কম্পাইল-টাইমেই জানা!
