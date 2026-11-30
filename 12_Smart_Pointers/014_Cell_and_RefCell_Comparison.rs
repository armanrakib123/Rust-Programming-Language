//! # 014: `Cell<T>` and `RefCell<T>` Comparison (সঠিক টুল নির্বাচন)
//!
//! `Cell<T>` এবং `RefCell<T>` উভয়ই single-threaded Interior Mutability দেয়, কিন্তু কাজ করার ধরন ভিন্ন:
//! - `Cell<T>`: ভেতরের মানটি কখনোই reference (`&T` / `&mut T`) হিসেবে ধার দেয় না; বরং মান **কপি/মুভ (get/set/replace/take)** করে।
//!   তাই এখানে কোনো Runtime borrow check নেই, **কোনো Panic নেই**, এবং কোনো extra flag byte-ও নেই!
//! - `RefCell<T>`: ভেতরের মানের reference (`Ref<T>`, `RefMut<T>`) ধার দেয়, তাই runtime-এ `BorrowFlag` চেক করে
//!   এবং নিয়ম ভাঙলে **Panic** করে।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - অযথা `RefCell<usize>` ব্যবহার না করে `Cell<usize>` ব্যবহার করা (Zero overhead + Panic-free)।
//! - `Cell::from_mut` এবং `Cell::as_slice_of_cells` এর মতো অ্যাডভান্সড std API জানা।

use std::cell::{Cell, RefCell};
use std::mem;

#[derive(Debug, Default)]
struct StatsWithCell {
    // Copy টাইপের জন্য Cell সেরা
    requests: Cell<u64>,
    errors: Cell<u64>,
}

impl StatsWithCell {
    fn record_ok(&self) {
        self.requests.set(self.requests.get() + 1);
    }

    fn record_err(&self) {
        self.requests.set(self.requests.get() + 1);
        self.errors.set(self.errors.get() + 1);
    }
}

/// non-Copy টাইপ (যেমন `String` বা `Vec`) এর সাথেও `Cell` ব্যবহার করা যায় `take()` / `replace()` দিয়ে!
struct NonCopyCellDemo {
    buffer: Cell<Vec<i32>>,
}

impl NonCopyCellDemo {
    fn push(&self, val: i32) {
        // সাময়িকভাবে খালি Vec বসিয়ে আসল Vec বের করে আনা হয় (কোনো heap allocation হয় না!)
        let mut vec = self.buffer.take();
        vec.push(val);
        self.buffer.set(vec);
    }
}

fn main() {
    // সাইজ তুলনা: Cell<u64>-এর সাইজ ঠিক u64-এর সমান (8 bytes), কিন্তু RefCell<u64> নেয় 16 bytes (BorrowFlag + padding)!
    println!(
        "u64: {}B, Cell<u64>: {}B, RefCell<u64>: {}B",
        mem::size_of::<u64>(),
        mem::size_of::<Cell<u64>>(),
        mem::size_of::<RefCell<u64>>()
    );

    let stats = StatsWithCell::default();
    stats.record_ok();
    stats.record_err();
    println!("Stats -> requests: {}, errors: {}", stats.requests.get(), stats.errors.get());

    // non-Copy Cell ব্যবহার
    let demo = NonCopyCellDemo {
        buffer: Cell::new(vec![1, 2]),
    };
    demo.push(3);
    println!("Non-copy Cell buffer: {:?}", demo.buffer.take());

    // `Cell::from_mut` ও `as_slice_of_cells`: &mut [T] কে &[Cell<T>] বানিয়ে নিরাপদে aliasing করা!
    let mut nums = [10, 20, 30];
    let cell_slice: &[Cell<i32>] = Cell::from_mut(&mut nums[..]).as_slice_of_cells();
    cell_slice[0].set(cell_slice[1].get() + cell_slice[2].get());
    println!("Slice mutated via Cell: {:?}", nums);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_has_zero_memory_overhead() {
        assert_eq!(mem::size_of::<Cell<u64>>(), mem::size_of::<u64>());
        assert!(mem::size_of::<RefCell<u64>>() > mem::size_of::<u64>());
    }

    #[test]
    fn test_non_copy_cell_take_and_set() {
        let demo = NonCopyCellDemo {
            buffer: Cell::new(Vec::new()),
        };
        demo.push(10);
        demo.push(20);
        let final_vec = demo.buffer.take();
        assert_eq!(final_vec, vec![10, 20]);
    }

    #[test]
    fn test_cell_replace() {
        let c = Cell::new(String::from("old"));
        let prev = c.replace(String::from("new"));
        assert_eq!(prev, "old");
        assert_eq!(c.into_inner(), "new");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কখন `Cell<T>` আর কখন `RefCell<T>`?
//    - যদি `T: Copy` হয় অথবা আপনি reference ছাড়াই `take()`/`replace()` করতে পারেন -> অবশ্যই `Cell<T>` (Zero-cost, Panic-free)।
//    - যদি বড় struct বা Vec-এর ভেতরকার উপাদানে `&T`/`&mut T` reference নিয়ে কাজ করতে হয় -> `RefCell<T>`।
// ২. `NonCopyCellDemo::push`-এ `take()` করার পর যদি মাঝপথে panic বা early return হয়, তবে `Cell`-এ খালি `Vec` থেকে যাবে—এটা খেয়াল রাখতে হয়।
// ৩. `Cell` বা `RefCell` কোনোটিই thread-safe নয়; thread-safe counter-এর জন্য `std::sync::atomic::AtomicU64` ব্যবহার করুন।
