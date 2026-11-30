//! # 017: Memory Leak Scenarios (Rust-এ মেমোরি লিক কখন হয়?)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - **Memory Leak safe Rust-এ সম্ভব!** ("Memory safety" মানে Use-After-Free বা Buffer Overflow না হওয়া,
//!   কিন্তু `Rc` reference cycle বা `Box::leak` বা `std::mem::forget` দিয়ে leak করা বৈধ!)।

use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    _name: &'static str,
    next: Option<Rc<RefCell<Node>>>,
    prev: Option<Weak<RefCell<Node>>>, // Weak দিয়ে cycle ভাঙা হয়েছে!
}

fn main() {
    // 1. Weak reference দিয়ে cycle-free doubly linked relation
    let first = Rc::new(RefCell::new(Node { _name: "A", next: None, prev: None }));
    let second = Rc::new(RefCell::new(Node { _name: "B", next: None, prev: Some(Rc::downgrade(&first)) }));
    first.borrow_mut().next = Some(Rc::clone(&second));
    println!("No cycle leak! first strong_count: {}", Rc::strong_count(&first));

    // 2. ইচ্ছাকৃত Leak (`Box::leak`): `'static` runtime config বানানোর valid টেকনিক!
    let static_slice: &'static str = Box::leak(String::from("global_runtime_id").into_boxed_str());
    println!("Intentionally leaked &'static str: {}", static_slice);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weak_prevents_cycle() {
        let a = Rc::new(RefCell::new(Node { _name: "A", next: None, prev: None }));
        let b = Rc::new(RefCell::new(Node { _name: "B", next: None, prev: Some(Rc::downgrade(&a)) }));
        a.borrow_mut().next = Some(Rc::clone(&b));
        let weak_b = Rc::downgrade(&b);
        drop(b);
        drop(a);
        assert!(weak_b.upgrade().is_none(), "Both nodes dropped cleanly!");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Classic: "Is `std::mem::forget` `unsafe`?" -> উত্তর: **না, এটি safe!** কারণ
//    memory leak করা memory unsafety নয় (যদিও destructor না চলায় logic/resource leak হতে পারে)।
