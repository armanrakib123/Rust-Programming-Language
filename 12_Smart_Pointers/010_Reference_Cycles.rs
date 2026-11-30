//! # 010: Reference Cycles & Memory Leaks (রেফারেন্স সাইকেল ও সমাধান)
//!
//! যখন দুটি বা ততোধিক `Rc<RefCell<T>>` একে অপরকে strong reference দিয়ে ধরে রাখে (যেমন A -> B এবং B -> A),
//! তখন কোনোটিই `strong_count == 0` অবস্থায় পৌঁছায় না—ফলে `Drop` কখনোই চলে না। একে Reference Cycle বলে।
//! এই ফাইলে আমরা দেখব কীভাবে Cycle তৈরি হয়, কীভাবে তা শনাক্ত করা যায় এবং কীভাবে `Weak` দিয়ে তা ঠিক করা যায়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - দীর্ঘস্থায়ী সার্ভারে Reference Cycle থাকলে ধীরে ধীরে OOM (Out Of Memory) ক্র্যাশ ঘটে।
//! - Rust-এর "Memory Safety" মানে UB-মুক্ত থাকা, Leak-মুক্ত থাকা নয়—এটি একটি ক্লাসিক ইন্টারভিউ প্রশ্ন!

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// ১. বিপজ্জনক ডিজাইন: সাইকেল তৈরি করতে সক্ষম List
#[derive(Debug)]
enum LeakyList {
    Cons(i32, RefCell<Rc<LeakyList>>),
    Nil,
}

impl LeakyList {
    fn tail(&self) -> Option<&RefCell<Rc<LeakyList>>> {
        match self {
            LeakyList::Cons(_, item) => Some(item),
            LeakyList::Nil => None,
        }
    }
}

/// ২. নিরাপদ ডিজাইন: Doubly Linked List যেখানে `prev` হলো `Weak`
struct SafeNode {
    value: i32,
    next: RefCell<Option<Rc<SafeNode>>>,
    prev: RefCell<Weak<SafeNode>>,
    drop_counter: Rc<RefCell<usize>>,
}

impl Drop for SafeNode {
    fn drop(&mut self) {
        *self.drop_counter.borrow_mut() += 1;
    }
}

fn create_safe_pair(drop_counter: &Rc<RefCell<usize>>) {
    let first = Rc::new(SafeNode {
        value: 1,
        next: RefCell::new(None),
        prev: RefCell::new(Weak::new()),
        drop_counter: Rc::clone(drop_counter),
    });
    let second = Rc::new(SafeNode {
        value: 2,
        next: RefCell::new(None),
        prev: RefCell::new(Weak::new()),
        drop_counter: Rc::clone(drop_counter),
    });

    // Forward: Strong (`Rc`), Backward: Weak (`Weak`)
    *first.next.borrow_mut() = Some(Rc::clone(&second));
    *second.prev.borrow_mut() = Rc::downgrade(&first);

    println!(
        "Pair inside scope -> first strong={}, second strong={}",
        Rc::strong_count(&first),
        Rc::strong_count(&second)
    );
} // এখানে `first` ও `second` উভয়ই সঠিকভাবে drop হবে!

fn main() {
    // --- অংশ ১: Reference Cycle-এর ডেমো (লক্ষ করুন: এখানে `a.tail()` প্রিন্ট করলে Stack Overflow হবে!) ---
    let a = Rc::new(LeakyList::Cons(5, RefCell::new(Rc::new(LeakyList::Nil))));
    println!("a initial rc count = {}", Rc::strong_count(&a));

    let b = Rc::new(LeakyList::Cons(10, RefCell::new(Rc::clone(&a))));
    println!("a rc count after b creation = {}", Rc::strong_count(&a));
    println!("b initial rc count = {}", Rc::strong_count(&b));

    if let Some(link) = a.tail() {
        // এখন `a`-এর tail `b`-কে নির্দেশ করছে, আর `b`-এর tail `a`-কে -> CYCLE!
        *link.borrow_mut() = Rc::clone(&b);
    }
    println!("Cycle তৈরির পর: b count = {}, a count = {}", Rc::strong_count(&b), Rc::strong_count(&a));
    // প্রোগ্রাম শেষ হলে `a` এবং `b`-র strong_count 2 থেকে 1 হবে, 0 হবে না -> Memory Leak!

    // --- অংশ ২: Weak ব্যবহার করে Leak-মুক্ত সমাধান ---
    let drops = Rc::new(RefCell::new(0));
    create_safe_pair(&drops);
    println!("Safe pair scope শেষে মোট Drop হয়েছে: {} টি নোড", *drops.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_doubly_linked_pair_does_not_leak() {
        let drops = Rc::new(RefCell::new(0));
        create_safe_pair(&drops);
        // দুটো নোডই scope শেষে মুক্ত হতে হবে
        assert_eq!(*drops.borrow(), 2);
    }

    #[test]
    fn test_cycle_keeps_strong_count_above_zero() {
        let a = Rc::new(LeakyList::Cons(1, RefCell::new(Rc::new(LeakyList::Nil))));
        let b = Rc::new(LeakyList::Cons(2, RefCell::new(Rc::clone(&a))));
        if let Some(link) = a.tail() {
            *link.borrow_mut() = Rc::clone(&b);
        }
        // b drop করার পরও a-এর strong_count 1 থেকে বেশি থাকে কারণ cycle-এ আটকা
        drop(b);
        assert_eq!(Rc::strong_count(&a), 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Graph বা Doubly Linked List করার তিনটি উপায় আছে:
//    (ক) `Rc<RefCell<T>>` + `Weak<RefCell<T>>` (সতর্কভাবে)।
//    (খ) Arena / Index-based Graph (`Vec<Node>` + `usize` index) — সবচেয়ে cache-friendly এবং cycle-safe!
//    (গ) `unsafe` raw pointer (`std::collections::LinkedList`-এর মতো)।
// ২. Production-এ Graph-এর জন্য প্রায়ই (খ) Arena / SlotMap প্যাটার্ন পছন্দ করা হয় কারণ এতে `RefCell` runtime panic নেই।
