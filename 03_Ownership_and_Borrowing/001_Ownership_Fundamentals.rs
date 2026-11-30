//! # Topic: Ownership Fundamentals (ওনারশিপ-এর মূল ভিত্তি)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Garbage Collector (GC) ছাড়া এবং manual `free()`/`delete` ছাড়াই compile-time-এ
//!   memory safety (No Use-After-Free, No Double-Free, No Memory Leaks) নিশ্চিত করার
//!   জন্য Rust-এর প্রধান উদ্ভাবন হলো **Ownership**।
//! - Google, AWS, ও Cloudflare Rust ব্যবহার করে কারণ GC pause ছাড়াই C/C++-এর মতো
//!   performance এবং zero-cost memory safety পাওয়া যায়।
//!
//! ## Core Concepts:
//! - RAII (Resource Acquisition Is Initialization): Scope শেষ হলে `drop()` অটো কল হয়।
//! - প্রতিটি value-র একজনই নির্দিষ্ট owner (মালিক) থাকে।
//! - String literal (`&str`) binary-র static read-only memory-তে থাকে, কিন্তু `String` Heap-এ থাকে।

/// একটি ফাংশন যা `String`-এর ownership গ্রহণ করে এবং স্কোপ শেষে তা drop করে।
pub fn consume_buffer(buf: String) -> usize {
    let len = buf.len();
    println!("Consuming buffer of {} bytes: '{}'", len, buf);
    len
    // এখানে `buf`-এর scope শেষ -> Rust স্বয়ংক্রিয়ভাবে `drop(buf)` কল করে Heap মেমরি মুক্ত করবে
}

/// Custom struct-এ `Drop` trait দেখিয়ে বোঝানো হয়েছে ঠিক কখন memory/resource মুক্ত হয়।
pub struct FileHandle {
    pub name: String,
}

impl Drop for FileHandle {
    fn drop(&mut self) {
        println!("[RAII Drop] রিসোর্স বন্ধ করা হচ্ছে: {}", self.name);
    }
}

fn main() {
    // 1. Scope ভিত্তিক memory lifecycle
    {
        let _handle = FileHandle {
            name: String::from("db_connection.sock"),
        };
        println!("Scope-এর ভেতরে কাজ চলছে...");
    } // <-- এখানে `_handle` স্বয়ংক্রিয়ভাবে drop হয়ে যাবে!
    println!("Scope-এর বাইরে এসে গেছি।\n");

    // 2. Ownership transfer (Heap-allocated String)
    let message = String::from("FAANG Rust Engineering");
    let byte_count = consume_buffer(message);
    println!("মোট বাইট ছিল: {}", byte_count);
    // নিচের লাইনটি uncomment করলে compile error হবে: "borrow of moved value: `message`"
    // println!("{}", message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consume_buffer() {
        let s = String::from("hello");
        assert_eq!(consume_buffer(s), 5);
    }

    #[test]
    fn test_raii_drop_order() {
        use std::cell::RefCell;
        use std::rc::Rc;

        struct Tracker(u8, Rc<RefCell<Vec<u8>>>);
        impl Drop for Tracker {
            fn drop(&mut self) {
                self.1.borrow_mut().push(self.0);
            }
        }

        let log = Rc::new(RefCell::new(Vec::new()));
        {
            let _a = Tracker(1, Rc::clone(&log));
            let _b = Tracker(2, Rc::clone(&log));
            // LIFO অর্ডারে drop হয়: প্রথমে _b (2), তারপর _a (1)
        }
        assert_eq!(*log.borrow(), vec![2, 1]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. LIFO Drop Order: একই scope-এ declare করা variables বিপরীত ক্রমে (Last-In, First-Out)
//    drop হয় — C++ stack unwinding-এর মতো।
// 2. Zero Runtime Overhead: Ownership checking সম্পূর্ণ compile-time ঘটনা; runtime-এ
//    কোনো reference counting বা GC pause নেই।
// 3. `std::mem::drop(x)`: কোনো lock বা বড় buffer scope শেষের আগেই মুক্ত করতে চাইলে
//    `drop(x)` কল করা যায় (যা আসলে ownership নিয়ে ফাঁকা ফাংশন শেষ করে দেয়)।
