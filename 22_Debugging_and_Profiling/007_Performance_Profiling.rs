//! # 007: Performance Profiling Fundamentals (পারফরম্যান্স প্রোফাইলিং ভিত্তি)
//!
//! ## Golden Rule of Performance Engineering:
//! - **Amdahl's Law**: যে অংশে প্রোগ্রামের 90% সময় কাটে (Hot Path), কেবল সেটিকে অপ্টিমাইজ
//!   করলেই আসল লাভ হয়; বাকি 10% নিয়ে সময় নষ্ট করবেন না।
//! - **Always profile `--release` builds with debug symbols (`debug = true`)!** Debug build
//!   প্রোফাইল করা সম্পূর্ণ অর্থহীন কারণ compiler optimizations বন্ধ থাকে।

use std::time::Instant;

pub fn slow_contains(haystack: &[i32], needles: &[i32]) -> usize {
    let mut hits = 0;
    for &n in needles {
        if haystack.contains(&n) {
            hits += 1;
        }
    }
    hits
}

pub fn fast_contains(haystack: &[i32], needles: &[i32]) -> usize {
    let set: std::collections::HashSet<i32> = haystack.iter().copied().collect();
    needles.iter().filter(|n| set.contains(n)).count()
}

fn main() {
    let hay: Vec<i32> = (0..5000).collect();
    let needles: Vec<i32> = (2500..3500).collect();

    let t1 = Instant::now();
    let h1 = slow_contains(&hay, &needles);
    let d1 = t1.elapsed();

    let t2 = Instant::now();
    let h2 = fast_contains(&hay, &needles);
    let d2 = t2.elapsed();

    println!("O(N*M) hits={} in {:?} vs O(N+M) hits={} in {:?}", h1, d1, h2, d2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slow_and_fast_match() {
        let hay = [1, 2, 3, 4, 5];
        let needles = [3, 5, 9];
        assert_eq!(slow_contains(&hay, &needles), fast_contains(&hay, &needles));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `std::hint::black_box(x)` দিয়ে compiler-কে dead-code elimination (সম্পূর্ণ হিসাবটাকে মুছে ফেলা)
//    থেকে আটকাতে হয় micro-benchmarking-এ!
