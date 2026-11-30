//! # 012: Valgrind and Rust (মেমোরি এরর ও লিক চেকিং — `memcheck` & `cachegrind`)
//!
//! ## CLI Commands (Linux):
//! ```bash
//! valgrind --leak-check=full --show-leak-kinds=all ./target/debug/my_app
//! valgrind --tool=callgrind ./target/release/my_app   # Instruction-level deterministic profiling!
//! kcachegrind callgrind.out.*                         # ভিজ্যুয়াল call graph দেখা
//! ```
//!
//! ## কেন Rust-এও Valgrind লাগে?
//! - Pure safe Rust-এ use-after-free হয় না, কিন্তু যখন আপনি **`unsafe` code** লেখেন বা
//!   **C/C++ FFI library** (`openssl`, `sqlite`, `rocksdb`) লিংক করেন, তখন C কোডের memory
//!   corruption ও leaks ধরতে Valgrind বা AddressSanitizer অপরিহার্য!

pub fn safe_buffer_sum(slice: &[u8]) -> u32 {
    slice.iter().map(|&b| b as u32).sum()
}

fn main() {
    let buf = vec![10u8, 20, 30, 40];
    println!("Buffer sum: {}", safe_buffer_sum(&buf));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_buffer_sum() {
        assert_eq!(safe_buffer_sum(&[1, 2, 3]), 6);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pure Rust `unsafe` কোডের Undefined Behavior ধরার সেরা টুল হলো **Miri** (`cargo +nightly miri test`),
//    কারণ Valgrind Rust-এর Stacked Borrows aliasing rules বুঝতে পারে না!
