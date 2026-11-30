//! # `Iterator` Trait (`std::iter::Iterator`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর `Iterator` trait হলো Zero-Cost Abstraction-এর সেরা উদাহরণ: চেন করা `.map()`,
//!   `.filter()`, `.take()` compile হয়ে C-style `for` loop-এর সমান fast assembly কোড তৈরি করে।
//! - Pagination, streaming log processing, এবং infinite sequence generation-এ এটি অপরিহার্য।
//!
//! Core Concepts:
//! - `Iterator` implement করতে কেবল দুটি জিনিস লাগে: `type Item;` এবং `fn next(&mut self) -> Option<Self::Item>`।
//! - বাকি ৭০+ method (যেমন `map`, `filter`, `fold`, `collect`) default implementation হিসেবে পাওয়া যায়!
//! - Fused Iterator & `size_hint()`: `next()` একবার `None` রিটার্ন করলে পরবর্তীতেও `None` দেওয়া ভালো
//!   এবং `size_hint()` দিয়ে pre-allocation optimize করা যায়।
//!
//! Time & Space Complexity:
//! - Lazy evaluation: `O(1)` memory per step (কোনো intermediate `Vec` তৈরি হয় না)।

/// একটি Bounded Exponential Backoff Sequence Generator।
/// Distributed system-এ retry delay (ms) গণনার জন্য বাস্তবসম্মত উদাহরণ।
pub struct ExponentialBackoff {
    current_ms: u64,
    max_ms: u64,
    remaining_attempts: usize,
}

impl ExponentialBackoff {
    pub fn new(initial_ms: u64, max_ms: u64, max_attempts: usize) -> Self {
        Self {
            current_ms: initial_ms,
            max_ms,
            remaining_attempts: max_attempts,
        }
    }
}

impl Iterator for ExponentialBackoff {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining_attempts == 0 {
            return None;
        }
        self.remaining_attempts -= 1;

        let delay = self.current_ms.min(self.max_ms);
        // Saturating multiplication ব্যবহার করা হয়েছে যাতে u64 overflow না হয়!
        self.current_ms = self.current_ms.saturating_mul(2).min(self.max_ms);
        Some(delay)
    }

    /// `size_hint` দিলে `.collect::<Vec<_>>()` আগে থেকেই সঠিক capacity allocate করতে পারে।
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining_attempts, Some(self.remaining_attempts))
    }
}

fn main() {
    let backoff = ExponentialBackoff::new(100, 1000, 6);
    println!("Size hint before iteration: {:?}", backoff.size_hint());

    let delays: Vec<u64> = backoff.collect();
    println!("Retry delays (ms): {:?}", delays);

    // Total retry wait time হিসাব করা হচ্ছে zero intermediate allocation-এ
    let total_wait: u64 = ExponentialBackoff::new(50, 500, 4).sum();
    println!("Total wait time for 4 retries: {} ms", total_wait);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backoff_sequence_and_cap() {
        let delays: Vec<u64> = ExponentialBackoff::new(100, 500, 5).collect();
        assert_eq!(delays, vec![100, 200, 400, 500, 500]);
    }

    #[test]
    fn test_zero_attempts_edge_case() {
        let mut iter = ExponentialBackoff::new(100, 1000, 0);
        assert_eq!(iter.size_hint(), (0, Some(0)));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Associated Type vs Generic: `Iterator` যদি `Iterator<Item>` (generic) হতো, তবে একটি
//!   type একাধিক `Iterator` implement করতে পারতো এবং প্রতিবার type annotation লাগতো।
//!   `type Item` (Associated Type) থাকায় প্রতি type-এর একটি নির্দিষ্ট item type থাকে।
// 2. Overflow Pitfall: Exponential growth বা Fibonacci iterator লেখার সময় `checked_mul`
//    বা `saturating_mul` ব্যবহার করুন, নতুবা debug build-এ arithmetic overflow panic হবে!
