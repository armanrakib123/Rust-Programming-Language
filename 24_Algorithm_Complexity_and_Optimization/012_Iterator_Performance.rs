//! # 012: Iterator Performance (Iterators vs Indexed Loops ও Bounds Check Elimination)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - অনেক C/C++ ডেভেলপার ভাবেন `for i in 0..arr.len()` ইটারেটরের চেয়ে দ্রুত। Rust-এ
//!   **উপরন্তু `.iter()` প্রায়শই দ্রুততর বা সমান**, কারণ `for i in 0..n { a[i] }` প্রতিবার
//!   bounds check করে (যদি না LLVM prove করতে পারে), আর `.iter()` pointer increment করে (0 bounds checks!)।

pub fn sum_indexed(slice: &[i64]) -> i64 {
    let mut s = 0;
    for i in 0..slice.len() {
        s += slice[i];
    }
    s
}

pub fn sum_iterator(slice: &[i64]) -> i64 {
    slice.iter().sum()
}

/// Chunked / Windowed iterator দিয়ে bounds check ছাড়াই moving average
pub fn moving_avg_window3(slice: &[f64]) -> Vec<f64> {
    slice.windows(3).map(|w| (w[0] + w[1] + w[2]) / 3.0).collect()
}

fn main() {
    let nums = [10, 20, 30, 40];
    assert_eq!(sum_indexed(&nums), sum_iterator(&nums));
    println!("Moving avg: {:?}", moving_avg_window3(&[1.0, 2.0, 3.0, 6.0]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iterator_perf_equivalence() {
        assert_eq!(sum_indexed(&[1, 2, 3]), sum_iterator(&[1, 2, 3]));
        assert_eq!(moving_avg_window3(&[3.0, 6.0, 9.0]), vec![6.0]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Iterator::fold` vs `try_fold`: Internal iteration (`for_each`, `try_fold`, `sum`) chained
//    iterators (`chain`, `flat_map`)-এ অনেক সময় `for` loop (`next()`) এর চেয়ে ভালো codegen দেয়!
