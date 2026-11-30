//! # 007: Custom Resource Guard (`#[must_use]`, Deref, ও State Cleanup Guard)
//!
//! Rust-এর `MutexGuard`, `RwLockReadGuard`, বা `RefMut` সবই Guard Pattern-এর উদাহরণ।
//! একটি Guard অবজেক্ট সাময়িকভাবে একটি রিসোর্স বা স্টেট পরিবর্তনের দায়িত্ব নেয় এবং স্কোপ শেষে
//! অবশ্যই আগের নিরাপদ অবস্থায় ফিরিয়ে আনে (যেমন environment/config override, active-request counter)।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - In-flight request counter: request শুরুতে +1, ফাংশন যেকোনো পথে (Ok / Err / Panic) শেষ হলেই -1!
//! - Panic-safe state machine বা Re-entrancy guard তৈরি।

use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicUsize, Ordering};

/// চলমান রিকোয়েস্টের সংখ্যা ট্র্যাক করা এবং একটি কনফিগ ওভাররাইড গার্ড।
#[must_use = "InFlightGuard ড্রপ হলেই counter কমে যায়; এটি ভেরিয়েবলে ধরে রাখুন!"]
struct InFlightGuard<'a, T> {
    counter: &'a AtomicUsize,
    resource: &'a mut T,
}

impl<'a, T> InFlightGuard<'a, T> {
    fn acquire(counter: &'a AtomicUsize, resource: &'a mut T) -> Self {
        counter.fetch_add(1, Ordering::SeqCst);
        Self { counter, resource }
    }
}

impl<'a, T> Deref for InFlightGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.resource
    }
}

impl<'a, T> DerefMut for InFlightGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.resource
    }
}

impl<'a, T> Drop for InFlightGuard<'a, T> {
    fn drop(&mut self) {
        // ফাংশন যেভাবেই শেষ হোক না কেন (normal return বা panic), counter অবশ্যই ১ কমবে!
        self.counter.fetch_sub(1, Ordering::SeqCst);
    }
}

fn handle_request(active_count: &AtomicUsize, buffer: &mut String, fail: bool) -> Result<usize, &'static str> {
    let mut guard = InFlightGuard::acquire(active_count, buffer);
    println!("রিকোয়েস্ট চলাকালীন active_count: {}", active_count.load(Ordering::SeqCst));
    guard.push_str("processed");
    if fail {
        return Err("Simulated failure");
    }
    Ok(guard.len())
}

fn main() {
    let active_requests = AtomicUsize::new(0);
    let mut shared_buf = String::new();

    let res = handle_request(&active_requests, &mut shared_buf, false);
    println!(
        "সফল রেজাল্ট: {:?}, শেষে active_count: {}",
        res,
        active_requests.load(Ordering::SeqCst)
    );

    let err = handle_request(&active_requests, &mut shared_buf, true);
    println!(
        "ব্যর্থ রেজাল্ট: {:?}, তবুও active_count: {}",
        err,
        active_requests.load(Ordering::SeqCst)
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    #[test]
    fn test_guard_decrements_even_on_panic() {
        let active = AtomicUsize::new(0);
        let mut buf = String::new();

        let result = catch_unwind(AssertUnwindSafe(|| {
            let mut g = InFlightGuard::acquire(&active, &mut buf);
            g.push_str("partial");
            assert_eq!(active.load(Ordering::SeqCst), 1);
            panic!("হঠাৎ ক্র্যাশ!");
        }));

        assert!(result.is_err());
        // Panic-এর সময় stack unwinding হয়ে Drop চলেছে, তাই counter অবশ্যই 0 হয়েছে!
        assert_eq!(active.load(Ordering::SeqCst), 0);
        assert_eq!(buf, "partial");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. গার্ড-এ `#[must_use]` ব্যবহার করা অত্যন্ত ভালো অভ্যাস; নাহলে কেউ `InFlightGuard::acquire(...)` লিখে
//    সেমিকোলন দিলে সেটি ওই লাইনেই ড্রপ হয়ে যাবে।
// ২. যদি গার্ড `Send` না হওয়া উচিত (যেমন OS thread-local বা MutexGuard যা একই thread-এ unlock হতে হবে),
//    তবে গার্ডে `PhantomData<*const ()>` যোগ করে বা `!Send` মার্কার দিয়ে অন্য thread-এ যাওয়া আটকানো যায়।
