//! # 011: Type Inference (টাইপ ইনফারেন্স ও হিন্ডলি-মিলনার স্টাইল রেজোলিউশন)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Rust আপনাকে C++/Java-এর মতো অপ্রয়োজনীয় boilerplate টাইপ লেখা থেকে মুক্তি দেয়,
//! অথচ Python/JS-এর মতো dynamic typing-এর ঝুঁকি রাখে না! কম্পাইলার ভেরিয়েবলের
//! **পরবর্তী ব্যবহার (subsequent usage)** দেখেও আগের লাইনের টাইপ নির্ধারণ করতে পারে।
//!
//! ## How Rust Type Inference Works
//! - শুধু ডিক্লারেশন লাইন নয়, পুরো ফাংশন বডির constraints একত্র করে (Hindley-Milner inspired)।
//! - কোনো সংখ্যায় টাইপ না থাকলে ডিফল্ট `i32` (integer) এবং `f64` (float) ধরা হয়—যদি না
//!   পরে অন্য কোনো নির্দিষ্ট টাইপের সাথে ব্যবহার হয়!

fn accept_u8(val: u8) -> u8 {
    val.saturating_add(1)
}

fn main() {
    // 1. Forward constraint inference:
    // প্রথম লাইনে `x`-এর কোনো টাইপ লেখা হয়নি; কিন্তু পরের লাইনে `accept_u8(x)` দেখে
    // কম্পাইলার বুঝে নেয় `x` হলো `u8`!
    let x = 10;
    let y = accept_u8(x);
    println!("Inferred u8: x={}, y={}", x, y);

    // 2. Generic container inference:
    // শুরুতে `Vec`-এর ভেতরের টাইপ অজানা, `push("rust")` দেখার পর তা `Vec<&str>` হয়ে যায়।
    let mut tags = Vec::new();
    tags.push("systems");
    tags.push("concurrency");
    println!("Inferred Vec<&str>: {:?}", tags);

    // 3. Closure parameter & return inference:
    // ক্লোজারের প্যারামিটার টাইপ প্রথম কল থেকেই লক হয়ে যায়।
    let square = |n| n * n;
    let sq_result = square(7_i64); // এখানে `square`-এর টাইপ `fn(i64) -> i64` হিসেবে লক হলো
    println!("Square of 7 (i64): {}", sq_result);

    // লক্ষ্য: নিচের লাইনটি আনকমেন্ট করলে কম্পাইল এরর হবে কারণ `square` ইতিমধ্যেই `i64`-এ লক!
    // let _other = square(3.5_f64);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inferred_u8_usage() {
        let v = 254;
        assert_eq!(accept_u8(v), 255);
        let max = 255;
        assert_eq!(accept_u8(max), 255);
    }

    #[test]
    fn test_vector_inference() {
        let mut nums = Vec::new();
        nums.push(10_i64);
        nums.push(20); // দ্বিতীয়টিও স্বয়ংক্রিয়ভাবে `i64` ইনফার হয়!
        assert_eq!(nums.iter().sum::<i64>(), 30);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Closure Type Lock Pitfall: জেনেরিক ফাংশনের সাথে ক্লোজার আলাদা! একটি ক্লোজারকে
//    প্রথমে `i32` দিয়ে কল করলে পরে একই ক্লোজার ভেরিয়েবলকে `f64` দিয়ে কল করা যায় না।
// 2. Integer Fallback (`i32`): যদি কোনো ইন্টেজারের ওপর কোনো টাইপ constraint না থাকে,
//    তবে Rust ডিফল্টভাবে `i32` ধরে নেয়। তাই `let n = 5_000_000_000;` ওভারফ্লো এরর দেবে যদি না
//    `i64` হিন্ট বা ব্যবহার থাকে।
// 3. Function Boundaries: ফাংশন সিগনেচারে inference নিষিদ্ধ, তাই বড় কোডবেসেও টাইপ এরর
//    লোকাল ফাংশনের ভেতরেই সীমাবদ্ধ থাকে।
