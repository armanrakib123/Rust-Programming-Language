//! # 013: Sanitizer Usage (ASan, TSan, MSan, LSAn & Miri)
//!
//! ## CLI Commands (Nightly Rust Sanitizers on Linux/macOS):
//! ```bash
//! # 1. AddressSanitizer (Out-of-bounds, Use-after-free in unsafe/FFI):
//! RUSTFLAGS="-Zsanitizer=address" cargo +nightly test --target x86_64-unknown-linux-gnu
//!
//! # 2. ThreadSanitizer (Data races in unsafe concurrency or FFI):
//! RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test --target x86_64-unknown-linux-gnu
//!
//! # 3. Miri (Rust-এর নিজস্ব Undefined Behavior interpreter — Windows/Linux/macOS সব জায়গায় চলে!):
//! rustup +nightly component add miri
//! cargo +nightly miri test
//! ```

/// Miri ও ASan-এর অধীনে `unsafe` pointer arithmetic যাচাই করার উদাহরণ
pub fn safe_unchecked_demo(arr: &[i32], idx: usize) -> Option<i32> {
    if idx < arr.len() {
        // SAFETY: উপরে `idx < arr.len()` যাচাই করা হয়েছে, তাই `get_unchecked` বৈধ ও UB-মুক্ত!
        Some(unsafe { *arr.get_unchecked(idx) })
    } else {
        None
    }
}

fn main() {
    let data = [10, 20, 30];
    println!("Index 1: {:?}, Index 5: {:?}", safe_unchecked_demo(&data, 1), safe_unchecked_demo(&data, 5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_miri_safe_unchecked() {
        let data = [7, 8, 9];
        assert_eq!(safe_unchecked_demo(&data, 2), Some(9));
        assert_eq!(safe_unchecked_demo(&data, 3), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Google/FAANG CI-তে প্রতিটি `unsafe` crate-এ **`cargo miri test`** চালানো হয়! এটি uninitialized
//    memory, invalid aliasing (`&mut` violations), এবং dangling pointers সঙ্গে সঙ্গে ধরে ফেলে।
