//! # 016: Compile-Time Computation (`const fn`, `const` blocks, Lookup Tables)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Hash tables, CRC32 lookup tables, prime sieves, এবং regex state tables runtime-এর বদলে
//!   **compile-time**-এ হিসাব করে binary-তে bake করে রাখলে startup latency = 0ms!

/// Compile-time Fibonacci (Loop ব্যবহার করা যায় `const fn`-এ!)
pub const fn fib_const(n: usize) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    let mut i = 0;
    while i < n {
        let next = a + b;
        a = b;
        b = next;
        i += 1;
    }
    a
}

/// Compile-time-এ তৈরি 10টি Fibonacci সংখ্যার Lookup Table (Binary-র `.rodata`-তে থাকবে!)
pub const FIB_TABLE: [u64; 10] = {
    let mut arr = [0u64; 10];
    let mut i = 0;
    while i < 10 {
        arr[i] = fib_const(i);
        i += 1;
    }
    arr
};

/// Compile-time Assertion: কোনো শর্ত মিথ্যা হলে কোড compile-ই হবে না!
const _: () = assert!(FIB_TABLE[9] == 34, "Compile-time math check failed!");

fn main() {
    println!("Compile-time FIB_TABLE: {:?}", FIB_TABLE);
    println!("fib_const(20) = {}", const { fib_const(20) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_const_table() {
        assert_eq!(FIB_TABLE, [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `const { ... }` inline const expressions Rust 1.79+ থেকে stable! এটি নিশ্চিত করে
//    expression-টি অবশ্যই compile-time-এ evaluated হবে।
