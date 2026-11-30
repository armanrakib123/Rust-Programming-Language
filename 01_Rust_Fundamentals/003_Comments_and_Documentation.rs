//! # 003: Comments and Documentation (কমেন্ট এবং ডকুমেন্টেশন স্ট্যান্ডার্ড)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! কোড লেখা হয় একবার, পড়া হয় শতবার। গুগল বা বড় ইঞ্জিনিয়ারিং টিমে কমেন্টে **"What"** (কোড কী করছে)
//! না লিখে **"Why"** (কেন এই ডিজাইন/ট্রেড-অফ নেওয়া হলো) লেখা হয়। Rust-এ `///` এবং `//!`
//! দিয়ে ফার্স্ট-ক্লাস ডকুমেন্টেশন ও কম্পাইল-টাইম DocTest তৈরি হয়।
//!
//! ## Comment Types in Rust
//! - `//`       : এক লাইনের লাইন কমেন্ট (Implementation-এর "Why" ব্যাখ্যা করতে)।
//! - `/* ... */`: ব্লক কমেন্ট (নেস্টেড ব্লক কমেন্টও Rust সাপোর্ট করে!)।
//! - `///`      : Outer Doc Comment (পরবর্তী ফাংশন, struct, enum-এর ডকুমেন্টেশন)।
//! - `//!`      : Inner Doc Comment (বর্তমান মডিউল বা ক্রেটের ডকুমেন্টেশন)।

/// একটি ইনপুট রেট পার্সেন্টেজকে `[0, 100]` সীমার মধ্যে ক্ল্যাম্প করে।
///
/// # Arguments
/// * `value` - ব্যবহারকারীর দেওয়া আনভ্যালিডেটেড মান।
///
/// # Returns
/// সর্বদা `0` থেকে `100`-এর মধ্যে একটি `u8` মান।
///
/// # Examples
/// ```
/// // এই কোডটি `rustdoc` দ্বারা টেস্ট হিসেবে চালানো যায়
/// let clamped = 120_u8.min(100);
/// assert_eq!(clamped, 100);
/// ```
pub fn clamp_percentage(value: i32) -> u8 {
    // নেতিবাচক মানকে শূন্যতে এবং ১০০-এর বেশি মানকে ১০০-তে নামানো হচ্ছে যাতে
    // ডাউনস্ট্রিম ক্যালকুলেশনে কোনো আন্ডারফ্লো বা ওভারফ্লো না হয়।
    if value < 0 {
        0
    } else if value > 100 {
        100
    } else {
        value as u8
    }
}

/// প্রোডাকশন রিভিউ-রেডি কমেন্ট উদাহরণ: জটিল বিটওয়াইজ ট্রিকের "Why" ব্যাখ্যা করা।
pub fn is_power_of_two(n: u64) -> bool {
    // কেন `n & (n - 1) == 0` কাজ করে?
    // কারণ 2-এর ঘাতে শুধুমাত্র একটি বিট `1` থাকে (যেমন 8 = 1000)। `n - 1` করলে
    // সেই বিটটি 0 হয় এবং ডানের সব বিট 1 হয় (0111), তাই bitwise AND শূন্য হয়।
    // n == 0 এজ কেস আলাদাভাবে বাদ দেওয়া হলো কারণ 0 পাওয়ার অফ টু নয়।
    n != 0 && (n & (n - 1)) == 0
}

fn main() {
    /* Rust-এ /* নেস্টেড ব্লক কমেন্ট */ সম্পূর্ণ বৈধ, যা C/C++-এ এরর দেয়! */
    println!("clamp(-5)  = {}", clamp_percentage(-5));
    println!("clamp(150) = {}", clamp_percentage(150));
    println!("is_power_of_two(64) = {}", is_power_of_two(64));
    println!("is_power_of_two(0)  = {}", is_power_of_two(0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp_percentage_boundaries() {
        assert_eq!(clamp_percentage(-100), 0);
        assert_eq!(clamp_percentage(0), 0);
        assert_eq!(clamp_percentage(42), 42);
        assert_eq!(clamp_percentage(100), 100);
        assert_eq!(clamp_percentage(999), 100);
    }

    #[test]
    fn test_power_of_two_edge_cases() {
        assert!(!is_power_of_two(0));
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(1024));
        assert!(!is_power_of_two(1023));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Code Review Standard: `// increment i by 1` ধরনের অপ্রয়োজনীয় কমেন্ট লিখবেন না।
//    বরং ইনভ্যারিয়েন্ট, Complexity, বা অ-স্বাভাবিক এজ কেসের কারণ (`Why`) লিখুন।
// 2. Sections in `///`: `cargo doc`-এ `# Examples`, `# Errors`, `# Panics`, `# Safety`
//    (বিশেষত `unsafe` ফাংশনে) লেখা Rust API Guidelines-এর অংশ।
