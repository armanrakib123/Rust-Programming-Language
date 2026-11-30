//! # 014: Zero-Cost Abstractions (জিরো-কস্ট অ্যাবস্ট্রাকশন)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Bjarne Stroustrup-এর নীতি ("What you don't use, you don't pay for; what you do use,
//!   you couldn't hand-code any better") Rust-এ Newtype, Iterators, এবং Generics-এ শতভাগ সত্য।

/// Newtype wrapper: Compile-time unit safety দেয়, কিন্তু runtime-এ শুধুই একটি `f64`!
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meters(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seconds(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetersPerSecond(pub f64);

pub fn compute_speed(d: Meters, t: Seconds) -> MetersPerSecond {
    MetersPerSecond(d.0 / t.0)
}

/// Iterator chain: `filter + map + sum` কোনো intermediate `Vec` allocate করে না!
pub fn sum_even_squares(nums: &[i64]) -> i64 {
    nums.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
}

fn main() {
    assert_eq!(std::mem::size_of::<Meters>(), std::mem::size_of::<f64>());
    let speed = compute_speed(Meters(100.0), Seconds(10.0));
    println!("Speed: {:?}, Even squares sum: {}", speed, sum_even_squares(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_cost() {
        assert_eq!(std::mem::size_of::<Meters>(), 8);
        assert_eq!(sum_even_squares(&[1, 2, 3, 4, 5]), 20);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Newtype (`struct UserId(u64)`) ও `#[repr(transparent)]` দিয়ে type confusion bug
//    (যেমন `order_id` আর `user_id` গুলিয়ে ফেলা) zero runtime cost-এ সম্পূর্ণ নির্মূল করা যায়!
