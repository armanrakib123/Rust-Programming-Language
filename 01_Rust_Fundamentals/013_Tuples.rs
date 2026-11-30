//! # 013: Tuples in Rust (টাপল, ডিস্ট্রাকচারিং ও পজিশনাল অ্যাক্সেস)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! হালকা ওয়েট ফাংশন রিটার্ন (যেমন `(min, max)` বা `(key, value)`), গ্রাফ অ্যালগরিদমে
//! কোঅর্ডিনেট `(row, col)`, এবং `Iterator::enumerate()` বা `.zip()`-এ টাপল ব্যাপকভাবে
//! ব্যবহৃত হয়। কোনো আলাদা `struct` ডিক্লেয়ার না করেই একাধিক ভিন্ন টাইপের ডেটা গ্রুপ করা যায়।
//!
//! ## Key Properties
//! - Stack-allocated, fixed-size।
//! - যদি সব এলিমেন্ট `Copy` হয়, তবে পুরো টাপলটিও `Copy` হয়।
//! - Single-element tuple লেখার সময় ট্রেইলিং কমা `(5,)` বাধ্যতামূলক (নইলে `(5)` শুধু ব্র্যাকেট!)।

/// একটি স্লাইস থেকে একক পাসে O(n) সময়ে `(min, max)` খুঁজে বের করে।
fn min_max(nums: &[i32]) -> Option<(i32, i32)> {
    let (&first, rest) = nums.split_first()?;
    let mut min_val = first;
    let mut max_val = first;

    for &n in rest {
        if n < min_val {
            min_val = n;
        }
        if n > max_val {
            max_val = n;
        }
    }
    Some((min_val, max_val))
}

/// Tuple Struct প্যাটার্ন (Newtype Pattern): প্রিমিটিভ টাইপকে টাইপ-সেফ র‍্যাপার দেওয়া।
/// যেমন: `UserId(u64)` এবং `OrderId(u64)` কখনোই ভুলে অদলবদল হবে না!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UserId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OrderId(u64);

fn fetch_order_for_user(user: UserId, order: OrderId) -> String {
    format!("User #{} -> Order #{}", user.0, order.0)
}

fn main() {
    // 1. Single-element tuple vs grouping parentheses
    let single_tuple = (42,);
    let grouped_int = (42);
    println!("single_tuple.0 = {}, grouped_int = {}", single_tuple.0, grouped_int);

    // 2. Destructuring & Swap (অস্থায়ী ভেরিয়েবল ছাড়াই টাপল দিয়ে সোয়াপ!)
    let (mut a, mut b) = (10, 20);
    (a, b) = (b, a);
    println!("Swapped: a={}, b={}", a, b);

    // 3. Min-Max single pass
    let samples = [42, -7, 19, 108, 0];
    if let Some((lo, hi)) = min_max(&samples) {
        println!("Min={}, Max={}", lo, hi);
    }

    // 4. Newtype Tuple Struct safety
    println!("{}", fetch_order_for_user(UserId(101), OrderId(9901)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_min_max_cases() {
        assert_eq!(min_max(&[]), None);
        assert_eq!(min_max(&[5]), Some((5, 5)));
        assert_eq!(min_max(&[3, -2, 9, 1]), Some((-2, 9)));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Newtype Pattern: Google/FAANG Rust কোডবেসে `struct Meters(f64)` এবং `struct Seconds(f64)`
//    এর মতো single-field tuple struct ব্যবহার করা হয় যাতে Compile-time-এই unit mismatch
//    আটকানো যায়—এবং এর রানটাইম মেমোরি ওভারহেড শূন্য (Zero-cost)!
// 2. Readability Limit: টাপলে ৩-৪টির বেশি ফিল্ড থাকলে `.0`, `.3` পড়া কঠিন হয়; তখন
//    named fields সহ `struct` ব্যবহার করা উচিত।
// 3. Trait Limit: Rust স্ট্যান্ডার্ড লাইব্রেরিতে সাধারণত ১২টি পর্যন্ত এলিমেন্টের টাপলে
//    `Debug`, `PartialEq`, `Eq` ইত্যাদি ইমপ্লিমেন্ট করা থাকে।
