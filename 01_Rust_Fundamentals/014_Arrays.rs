//! # 014: Arrays in Rust (অ্যারে, মেমোরি লেআউট ও বাউন্ডস সেফটি)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! অ্যারে `[T; N]` হলো contiguous (পাশাপাশি) মেমোরি ব্লক—যা CPU L1/L2 Cache-এর জন্য
//! সবচেয়ে বন্ধুত্বপূর্ণ ডেটা স্ট্রাকচার। Rust-এ `[T; N]`-এর দৈর্ঘ্য `N` স্বয়ং টাইপের অংশ
//! (`[i32; 3]` এবং `[i32; 4]` সম্পূর্ণ আলাদা টাইপ), ফলে অসংখ্য বাগ কম্পাইল-টাইমেই ধরা পড়ে।
//!
//! ## Array vs Vec
//! - `[T; N]`: Fixed length at compile time, Stack-allocated (যদি ভ্যালু স্ট্যাকে থাকে)।
//! - `Vec<T>`: Dynamic length at runtime, Heap-allocated buffer।

/// ফিক্সড-সাইজ লুকআপ টেবিল: O(1) সময়ে দিন বা মাসের নাম খোঁজা।
fn weekday_name(day_index: usize) -> Option<&'static str> {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    // `.get()` ব্যবহার করলে প্যানিক ছাড়াই Option পাওয়া যায় (Bounds safe!)
    DAYS.get(day_index).copied()
}

/// Const Generics (`const N: usize`): যেকোনো ফিক্সড সাইজের অ্যারের গড় বের করার জেনেরিক ফাংশন।
fn array_sum<const N: usize>(arr: &[i32; N]) -> i64 {
    arr.iter().map(|&x| i64::from(x)).sum()
}

/// ডট প্রোডাক্ট: একই দৈর্ঘ্য `N` নিশ্চিত করে Compile-time-এ!
/// আলাদা দৈর্ঘ্যের অ্যারে পাস করলে কোড কম্পাইলই হবে না।
fn dot_product<const N: usize>(a: &[i32; N], b: &[i32; N]) -> i64 {
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| i64::from(x) * i64::from(y))
        .sum()
}

fn main() {
    // 1. Repeat syntax: `[value; count]` (Copy types-এর জন্য)
    let zeros = [0_i32; 5];
    println!("Zero-initialized array: {:?}", zeros);

    // 2. Safe `.get()` indexing
    println!("Day 0: {:?}, Day 9: {:?}", weekday_name(0), weekday_name(9));

    // 3. Const Generics দিয়ে compile-time length safety
    let v1 = [1, 2, 3];
    let v2 = [4, 5, 6];
    println!("Sum: {}, Dot product: {}", array_sum(&v1), dot_product(&v1, &v2));

    // 4. `std::array::from_fn`: Non-Copy বা ইনডেক্স-নির্ভর অ্যারে তৈরি
    let squares: [usize; 5] = std::array::from_fn(|i| i * i);
    println!("Squares via from_fn: {:?}", squares);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weekday_lookup_bounds() {
        assert_eq!(weekday_name(0), Some("Mon"));
        assert_eq!(weekday_name(6), Some("Sun"));
        assert_eq!(weekday_name(7), None);
    }

    #[test]
    fn test_dot_product_const_generic() {
        assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), 32);
        assert_eq!(dot_product(&[], &[]), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Non-Copy Array Initialization Pitfall: `[String::new(); 4]` কম্পাইল হবে না কারণ
//    `String` হলো `Copy` নয়! সমাধান: `std::array::from_fn(|_| String::new())` ব্যবহার করুন।
// 2. Const Generics: `[T; N]`-কে জেনেরিক করতে Rust 1.51+ এ `const N: usize` ব্যবহার করে
//    compile-time-এই ডাইমেনশন ম্যাচিং (যেমন Matrix Multiplication) নিশ্চিত করা যায়।
// 3. Passing Arrays: বড় অ্যারে ভ্যালু হিসেবে পাস করলে পুরো মেমোরি কপি হয়; তাই সাধারণত
//    রেফারেন্স `&[T; N]` বা আরও ফ্লেক্সিবল স্লাইস `&[T]` পাস করা হয়।
