//! # 011: Memory Leak Detection (Rust-এ লিক শনাক্তকরণ ও প্রতিরোধ)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Safe Rust-এ `Rc`/`Arc` reference cycle, unbounded `HashMap` cache, অথবা `mem::forget`
//!   দিয়ে memory leak হতে পারে — যা দীর্ঘক্ষণ চলা সার্ভিসকে (OOM Killer দ্বারা) ক্র্যাশ করায়!

use std::sync::{Arc, Mutex, Weak};

struct Parent {
    children: Mutex<Vec<Arc<Child>>>,
}

struct Child {
    // এখানে `Arc<Parent>` রাখলে Reference Cycle হয়ে চিরজীবন leak হতো! তাই `Weak`!
    _parent: Weak<Parent>,
}

fn create_safe_tree() -> Weak<Parent> {
    let parent = Arc::new(Parent {
        children: Mutex::new(Vec::new()),
    });
    let child = Arc::new(Child {
        _parent: Arc::downgrade(&parent),
    });
    parent.children.lock().unwrap().push(child);
    Arc::downgrade(&parent)
    // `parent` এখানে drop হবে, আর `Weak` থাকায় cycle নেই -> সব memory মুক্ত!
}

fn main() {
    let weak_parent = create_safe_tree();
    println!("Is parent leaked/alive after scope? {}", weak_parent.upgrade().is_some());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_arc_cycle_leak() {
        let w = create_safe_tree();
        assert!(w.upgrade().is_none());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Production Memory Leak Checklist:
//    (a) Bounded caches (`lru` / `moka` with max capacity & TTL) ব্যবহার করুন।
//    (b) `tokio::spawn` tasks যেন চিরকাল channel/lock-এ আটকে না থাকে।
//    (c) `Rc`/`Arc` parent back-pointers সবসময় `Weak` করুন।
