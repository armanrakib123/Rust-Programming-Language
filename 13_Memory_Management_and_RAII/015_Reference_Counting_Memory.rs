//! # 015: Reference Counting Memory (`Rc<T>` ও `Arc<T>`-এর মেমোরি কাঠামো)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - `Rc` / `Arc` কেবল pointer নয়; Heap-এ `T`-এর সাথে আরও দুটি counter (`strong`, `weak`) রাখে!
//! - যখন `strong == 0`, তখন `T` drop হয়; কিন্তু `weak > 0` থাকলে heap allocation তখনই মুক্ত হয়
//!   যখন `weak == 0` হয়!

use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("Shared Config"));
    println!("Initial -> strong: {}, weak: {}", Rc::strong_count(&a), Rc::weak_count(&a));

    let b = Rc::clone(&a);
    let w = Rc::downgrade(&a);
    println!("After clone+weak -> strong: {}, weak: {}", Rc::strong_count(&a), Rc::weak_count(&a));

    drop(b);
    drop(a);
    // এখন strong == 0, তাই ভেতরের String drop হয়ে গেছে, যদিও weak allocation বেঁচে ছিল
    println!("Weak upgrade after all strong dropped: {:?}", w.upgrade());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rc_counts() {
        let r1 = Rc::new(100);
        let r2 = Rc::clone(&r1);
        let w = Rc::downgrade(&r1);
        assert_eq!(Rc::strong_count(&r1), 2);
        assert_eq!(Rc::weak_count(&r1), 1);
        drop(r1);
        drop(r2);
        assert!(w.upgrade().is_none());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Rc::make_mut` Copy-on-Write দেয়: `strong_count == 1` হলে in-place mutate করে, নাহলে clone করে!
// 2. `Arc<str>` বা `Arc<[T]>` ব্যবহার করলে `Arc<String>` / `Arc<Vec<T>>`-এর double indirection বাঁচে!
