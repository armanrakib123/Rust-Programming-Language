//! # 004: Rc<T> Basics (Reference Counted Shared Ownership)
//!
//! `Rc<T>` (Reference Counted) হলো single-threaded পরিবেশে একাধিক মালিক (Multiple Owners) রাখার Smart Pointer।
//! Rust-এর সাধারণ rule অনুযায়ী একটি value-র একজনই owner থাকে, কিন্তু Graph বা shared config-এর মতো
//! ক্ষেত্রে একই ডেটার মালিক একাধিক অংশ হতে পারে—সেখানে `Rc<T>` ব্যবহৃত হয়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - DAG (Directed Acyclic Graph), shared immutable AST, বা UI component tree-তে ডেটা clone না করে share করা।
//! - মনে রাখা জরুরি: `Rc<T>` thread-safe নয় (`!Send`, `!Sync`), কারণ এর counter non-atomic।
//!
//! ## Complexity:
//! - `Rc::clone(&rc)`: O(1) — শুধুমাত্র integer reference count ১ বাড়ায়, গভীর কপি (deep copy) করে না!
//! - `Drop`: O(1) — count কমায়; count ০ হলেই ভেতরের `T` ও Heap allocation মুক্ত হয়।

use std::rc::Rc;

#[derive(Debug)]
struct SharedConfig {
    service_name: String,
    max_retries: u32,
}

impl Drop for SharedConfig {
    fn drop(&mut self) {
        println!(">>> SharedConfig '{}' মেমরি থেকে মুক্ত হচ্ছে!", self.service_name);
    }
}

struct Worker {
    id: u32,
    // একই কনফিগারেশনের shared মালিকানা
    config: Rc<SharedConfig>,
}

impl Worker {
    fn report(&self) {
        println!(
            "Worker #{} -> service: {}, max_retries: {}, active_owners: {}",
            self.id,
            self.config.service_name,
            self.config.max_retries,
            Rc::strong_count(&self.config)
        );
    }
}

/// দুটো পৃথক branch একই tail node share করছে (Graph / Shared Tail)।
#[derive(Debug)]
enum SharedList {
    Node(i32, Rc<SharedList>),
    Nil,
}

fn main() {
    let config = Rc::new(SharedConfig {
        service_name: "AuthService".to_string(),
        max_retries: 3,
    });
    println!("প্রাথমিক strong_count: {}", Rc::strong_count(&config));

    let w1 = Worker {
        id: 1,
        // `config.clone()` লেখার চেয়ে `Rc::clone(&config)` লেখা idiomatic—যাতে বোঝা যায় এটি shallow pointer copy
        config: Rc::clone(&config),
    };
    {
        let w2 = Worker {
            id: 2,
            config: Rc::clone(&config),
        };
        w1.report();
        w2.report();
        println!("Inner scope-এ strong_count: {}", Rc::strong_count(&config));
    } // এখানে `w2` drop হয়, count ৩ থেকে ২ হয় (কিন্তু SharedConfig drop হয় না!)

    println!("Inner scope-এর পর strong_count: {}", Rc::strong_count(&config));
    drop(w1);
    println!("w1 drop-এর পর strong_count: {}", Rc::strong_count(&config));

    // Shared tail-এর উদাহরণ: a -> [5, 10] এবং b -> [3, 5, 10]
    let tail = Rc::new(SharedList::Node(
        5,
        Rc::new(SharedList::Node(10, Rc::new(SharedList::Nil))),
    ));
    let branch_a = SharedList::Node(4, Rc::clone(&tail));
    let branch_b = SharedList::Node(3, Rc::clone(&tail));
    println!(
        "Shared tail strong_count: {} (branch_a={:?}, branch_b={:?})",
        Rc::strong_count(&tail),
        branch_a,
        branch_b
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct DropTracker(Rc<Cell<usize>>);
    impl Drop for DropTracker {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn test_rc_drops_only_when_last_owner_drops() {
        let drop_count = Rc::new(Cell::new(0));
        let owner1 = Rc::new(DropTracker(Rc::clone(&drop_count)));
        let owner2 = Rc::clone(&owner1);

        assert_eq!(Rc::strong_count(&owner1), 2);
        drop(owner1);
        assert_eq!(drop_count.get(), 0); // এখনো owner2 বেঁচে আছে
        assert_eq!(Rc::strong_count(&owner2), 1);

        drop(owner2);
        assert_eq!(drop_count.get(), 1); // এখন আসল value drop হয়েছে
    }

    #[test]
    fn test_rc_ptr_eq() {
        let a = Rc::new(String::from("hello"));
        let b = Rc::clone(&a);
        let c = Rc::new(String::from("hello"));

        assert!(Rc::ptr_eq(&a, &b)); // একই Heap allocation
        assert!(!Rc::ptr_eq(&a, &c)); // সমান মান হলেও ভিন্ন Heap allocation
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `Rc<T>` কেবল immutable reference (`&T`) দেয়! মিউটেট করতে চাইলে `Rc<RefCell<T>>` বা `Rc::make_mut` (Copy-on-Write) লাগে।
// ২. কেন `Rc::clone(&x)` লেখা ভালো? কারণ `x.clone()` দেখে পাঠকের মনে হতে পারে পুরো `T` deep copy হচ্ছে।
// ৩. `Rc<T>` কে অন্য thread-এ `std::thread::spawn` দিয়ে পাঠালে compile error হবে কারণ `Rc` implements `!Send`।
