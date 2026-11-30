//! # 019: Smart Pointer Thread Safety (`Send` ও `Sync` Trait গভীর বিশ্লেষণ)
//!
//! Rust-এর Fearless Concurrency-র ভিত্তি হলো দুটি Marker Trait:
//! - `Send`: একটি টাইপের মালিকানা নিরাপদে এক thread থেকে অন্য thread-এ **transfer (move)** করা যায়।
//! - `Sync`: একটি টাইপের shared reference (`&T`) একাধিক thread-এ নিরাপদে **share** করা যায় (`T: Sync` মানেই `&T: Send`)।
//!
//! ## Smart Pointer-গুলোর `Send` / `Sync` তালিকা:
//! - `Box<T>`: `Send` যদি `T: Send`; `Sync` যদি `T: Sync`।
//! - `Rc<T>`: **`!Send` এবং `!Sync`** (কারণ non-atomic ref count)।
//! - `Cell<T>` / `RefCell<T>`: `Send` (যদি `T: Send`), কিন্তু **`!Sync`** (কারণ non-atomic interior mutability)।
//! - `Arc<T>`: `Send + Sync` কেবল তখনই যখন **`T: Send + Sync`**!
//! - `Mutex<T>`: `Send + Sync` যখন **`T: Send`** (লক্ষ করুন: `T: Sync` না হলেও `Mutex<T>: Sync`! কারণ Mutex একসাথে একজনকেই অ্যাক্সেস দেয়!)।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - `Mutex<RefCell<T>>` বা `Arc<Mutex<Rc<T>>>` কেন compile হয় বা হয় না—তার কারণ ব্যাখ্যা করা।

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

/// Compile-time trait bound যাচাই করার হেল্পার ফাংশন।
fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

/// একটি অবজেক্ট যা `Send` কিন্তু `Sync` নয় (যেমন `RefCell<Vec<i32>>`)।
/// একে `Mutex`-এর ভেতর রাখলে পুরো `Mutex<RefCell<...>>` কিন্তু `Sync` হয়ে যায়!
struct NonSyncWrapper {
    inner: RefCell<Vec<i32>>,
}

fn main() {
    // Compile-time যাচাই: এগুলো সব কম্পাইল হবে!
    assert_send::<Box<i32>>();
    assert_sync::<Box<i32>>();
    assert_send::<Arc<Mutex<i32>>>();
    assert_sync::<Arc<Mutex<i32>>>();

    // মজার ফ্যাক্ট: `RefCell` !Sync হলেও `Mutex<RefCell<T>>` হলো Send + Sync (যদি T: Send)!
    assert_send::<Mutex<NonSyncWrapper>>();
    assert_sync::<Mutex<NonSyncWrapper>>();

    // বাস্তব ব্যবহার: `Arc<Mutex<NonSyncWrapper>>` thread-এ পাঠানো
    let shared = Arc::new(Mutex::new(NonSyncWrapper {
        inner: RefCell::new(vec![1, 2]),
    }));

    let clone = Arc::clone(&shared);
    let handle = thread::spawn(move || {
        let guard = clone.lock().unwrap();
        guard.inner.borrow_mut().push(3);
    });
    handle.join().unwrap();

    println!(
        "NonSyncWrapper inside Arc<Mutex<...>>: {:?}",
        shared.lock().unwrap().inner.borrow()
    );

    // নোট: নিচেরগুলো Compile Error দেবে (কারণ Rc হলো !Send এবং !Sync):
    // assert_send::<Rc<i32>>();
    // assert_sync::<Arc<RefCell<i32>>>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_send_sync_traits_for_smart_pointers() {
        assert_send::<Box<String>>();
        assert_sync::<Arc<String>>();
        assert_send::<RefCell<i32>>(); // RefCell Send হতে পারে (যতক্ষণ না share হচ্ছে)
        assert_sync::<Arc<Mutex<RefCell<i32>>>>();
    }

    #[test]
    fn test_rc_works_safely_on_single_thread() {
        // Rc !Send হলেও single thread-এ সম্পূর্ণ বৈধ
        let rc = Rc::new(100);
        let rc2 = Rc::clone(&rc);
        assert_eq!(*rc + *rc2, 200);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. FAANG ক্লাসিক প্রশ্ন: "`Arc<RefCell<T>>` কি Compile হয়?"
//    উত্তর: হ্যাঁ, টাইপ হিসেবে লেখা যায়, কিন্তু এটি `!Send` ও `!Sync` হওয়ায় কোনো `thread::spawn`-এ পাঠানো যাবে না!
//    কারণ `Arc<T>: Send + Sync` হতে হলে `T: Send + Sync` হতে হয়, আর `RefCell<T>` হলো `!Sync`।
// ২. অপরদিকে `Mutex<T>: Sync` হতে কেবল `T: Send` লাগে (`T: Sync` লাগে না), কারণ `Mutex` নিশ্চিত করে যে
//    যেকোনো মুহূর্তে কেবল একটি thread-ই `&T` বা `&mut T` অ্যাক্সেস করছে!
// ৩. `*const T` ও `*mut T` (Raw pointers) উভয়ই `!Send` এবং `!Sync`—যাতে ভুলবশত thread-এ না যায়।
