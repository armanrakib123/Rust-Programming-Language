//! # 016: Interior Mutability Memory (`Cell`, `RefCell`, `UnsafeCell` মেমোরি মডেল)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ shared reference (`&T`) থেকেও ভেতরের ডেটা বদলানোর একমাত্র বৈধ পথ হলো `UnsafeCell<T>`।
//! - `Cell`, `RefCell`, `Mutex`, `RwLock`, `AtomicU64` — সবগুলোর মূলে আছে `UnsafeCell<T>`!

use std::cell::{Cell, RefCell};
use std::mem::size_of;

fn main() {
    // Cell<T> runtime borrow flag রাখে না (Copy types-এর জন্য zero overhead!)
    println!("size_of Cell<u64>: {}", size_of::<Cell<u64>>());
    // RefCell<T> runtime-এ একটি `isize` borrow counter রাখে (+8 bytes on 64-bit)
    println!("size_of RefCell<u64>: {}", size_of::<RefCell<u64>>());

    let c = Cell::new(10);
    c.set(20);
    println!("Cell value: {}", c.get());

    let rc = RefCell::new(vec![1, 2]);
    rc.borrow_mut().push(3);
    println!("RefCell value: {:?}", rc.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interior_mutability_sizes() {
        assert_eq!(size_of::<Cell<u64>>(), size_of::<u64>());
        assert!(size_of::<RefCell<u64>>() > size_of::<u64>());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Transmuting `&T` to `&mut T` সরাসরি Undefined Behavior (UB) — `UnsafeCell` ছাড়া LLVM
//    `&T`-কে immutable ধরে optimize করে!
