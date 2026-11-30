//! # Documentation Tests in Rust
//! 
//! এই মডিউলে ডক টেস্ট (`cargo test --doc`) বা ডক কমেন্টে কোড স্নিপেট লিখে কীভাবে টেস্ট করতে হয় তা দেখানো হয়েছে।
//!
//! ## Core Concepts:
//! 1. **Doc comments (`///`)**: কোডের কার্যকারিতা ডকুমেন্ট করার পাশাপাশি তার ভেতরে লেখা কোড ব্লক স্বয়ংক্রিয়ভাবে টেস্ট হিসেবে রান করে।
//! 2. **Example blocks**: ````rust` ব্লকের ভেতরে কোড লিখে API এর ব্যবহার নিশ্চিত করা।
//! 3. `#` প্রিফিক্স দিয়ে লাইনের ভেতরের দৃশ্যমান কোড ছোট রেখে ইম্পোর্ট বা সেটআপ হাইড করা যায়।

/// দুটি সংখ্যার গুণফল নির্ণয় করে।
///
/// # Examples
///
/// ```
/// use crate::multiply;
///
/// let ans = multiply(3, 4);
/// assert_eq!(ans, 12);
/// ```
pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

fn main() {
    println!("=== Documentation Tests Demo ===");
    let result = multiply(5, 6);
    println!("5 * 6 = {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiply_unit() {
        assert_eq!(multiply(7, 8), 56);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Outdated Docs**: ডক কমেন্টের কোড টেস্ট হওয়ায় ডকুমেন্টেশন কখনো পুরানো বা ভুল হওয়ার সুযোগ থাকে না—এটি একটি দুর্দান্ত প্রিভেন্টিভ মেকানিজম।
// 2. **Hidden Setup**: জটিল সেটআপের জন্য `#` ব্যবহার করে অপ্রয়োজনীয় কোড ইউজারদের দৃষ্টি থেকে আড়াল করা যায়।
