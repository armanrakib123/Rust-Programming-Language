//! # `Drop` Trait ও RAII (Resource Acquisition Is Initialization)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - C++-এর Destructor-এর মতো Rust-এ `Drop` হলো RAII-এর ভিত্তি।
//! - File handles, Sockets, `MutexGuard`, Database transactions, এবং Temporary files
//!   scope থেকে বের হওয়া মাত্রই deterministic-ভাবে পরিষ্কার (cleanup) হয়—কোনো Garbage Collector ছাড়াই!
//!
//! Core Concepts:
//! - Drop Order: Local variables তৈরি হওয়ার উল্টো ক্রমে (LIFO - Stack order) drop হয়।
//! - Struct fields ঘোষিত ক্রমে (top-to-bottom) drop হয়।
//! - `drop(&mut self)` সরাসরি কল করা যায় না (`explicit destructor calls not allowed`);
//!   বদলে `std::mem::drop(val)` ব্যবহার করে আগেই ownership move করে drop করা যায়।
//! - `Copy` এবং `Drop` একসাথে implement করা যায় না।
//!
//! Time & Space Complexity:
//! - Deterministic `O(1)` বা resource cleanup cost; zero GC pause!

use std::sync::atomic::{AtomicUsize, Ordering};

/// চলমান active resource সংখ্যা ট্র্যাক করার জন্য একটি atomic counter
static ACTIVE_RESOURCES: AtomicUsize = AtomicUsize::new(0);

/// একটি Simulated File/Connection Lock Guard (RAII pattern)
pub struct ScopedGuard {
    name: String,
    log: Option<Vec<String>>,
}

impl ScopedGuard {
    pub fn acquire(name: &str) -> Self {
        ACTIVE_RESOURCES.fetch_add(1, Ordering::SeqCst);
        println!("[ACQUIRE] {}", name);
        Self {
            name: name.to_string(),
            log: Some(Vec::new()),
        }
    }

    pub fn record(&mut self, msg: &str) {
        if let Some(ref mut l) = self.log {
            l.push(msg.to_string());
        }
    }
}

impl Drop for ScopedGuard {
    fn drop(&mut self) {
        ACTIVE_RESOURCES.fetch_sub(1, Ordering::SeqCst);
        let count = self.log.as_ref().map_or(0, |v| v.len());
        println!("[DROP] {} (recorded {} events)", self.name, count);
    }
}

/// Drop order (LIFO) যাচাই করার helper
pub struct OrderTracker<'a> {
    id: &'static str,
    history: &'a mut Vec<&'static str>,
}

impl<'a> Drop for OrderTracker<'a> {
    fn drop(&mut self) {
        // এখানে mutable borrow থাকায় আলাদা উদাহরণে cell বা mutex ছাড়া শুধু demo-র জন্য
        // সরাসরি Drop order দেখাচ্ছি; নিচে Cell/RefCell ছাড়া সহজ Vec ownership নয়, তাই RefCell ব্যবহার নিরাপদ।
        let _ = self.id;
        let _ = &self.history;
    }
}

use std::cell::RefCell;

pub struct DropRecorder<'a> {
    pub label: &'static str,
    pub log: &'a RefCell<Vec<&'static str>>,
}

impl<'a> Drop for DropRecorder<'a> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.label);
    }
}

fn main() {
    {
        let mut g1 = ScopedGuard::acquire("db_conn_1");
        g1.record("BEGIN TX");

        let g2 = ScopedGuard::acquire("mutex_lock_2");
        println!("Active resources now: {}", ACTIVE_RESOURCES.load(Ordering::SeqCst));

        // গ2-কে আগেই drop করা হচ্ছে (যেমন lock আগেই release করতে চাইলে)
        std::mem::drop(g2);
        println!("Active after early drop: {}", ACTIVE_RESOURCES.load(Ordering::SeqCst));
        // scope শেষে g1 স্বয়ংক্রিয়ভাবে drop হবে
    }
    println!("Active after scope: {}", ACTIVE_RESOURCES.load(Ordering::SeqCst));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lifo_drop_order() {
        let log = RefCell::new(Vec::new());
        {
            let _first = DropRecorder { label: "first", log: &log };
            let _second = DropRecorder { label: "second", log: &log };
            let _third = DropRecorder { label: "third", log: &log };
        }
        // LIFO: প্রথমে third, তারপর second, সবশেষে first drop হবে
        assert_eq!(*log.borrow(), vec!["third", "second", "first"]);
    }

    #[test]
    fn test_early_drop_with_mem_drop() {
        let log = RefCell::new(Vec::new());
        let a = DropRecorder { label: "a", log: &log };
        let _b = DropRecorder { label: "b", log: &log };
        drop(a); // `a` আগেই drop হলো
        assert_eq!(*log.borrow(), vec!["a"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `std::mem::drop` আসলে কী? এটি একটি খালি generic ফাংশন: `pub fn drop<T>(_x: T) {}`!
//    এটি শুধু value-টির ownership নিয়ে নেয় এবং ফাংশন শেষে value-টি scope-এর বাইরে গিয়ে drop হয়।
// 2. Panic inside `Drop`: `Drop::drop`-এর ভেতর panic করা খুবই বিপজ্জনক! যদি কোনো thread
//    আগে থেকেই panic unwinding অবস্থায় থাকে এবং `Drop` আবার panic করে (double panic),
//    তাহলে পুরো process সাথে সাথে abort হয়ে যাবে।
// 3. `Rc`/`Arc` Cycle Leak: Reference cycle তৈরি করলে `Drop` কখনোই কল নাও হতে পারে (Memory Leak,
//    যদিও Rust-এ memory leak করা `safe` হিসেবে গণ্য হয়)।
