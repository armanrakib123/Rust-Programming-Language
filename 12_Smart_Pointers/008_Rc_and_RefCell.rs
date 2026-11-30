//! # 008: Combining `Rc<T>` and `RefCell<T>` (`Rc<RefCell<T>>`)
//!
//! `Rc<T>` একাধিক মালিকানা (Multiple Ownership) দেয় কিন্তু শুধু immutable অ্যাক্সেস দেয়।
//! `RefCell<T>` Interior Mutability দেয় কিন্তু শুধু একক মালিকানায় থাকে।
//! এই দুটিকে একসাথে `Rc<RefCell<T>>` হিসেবে ব্যবহার করলে একটি ডেটার **একাধিক মালিক** থাকতে পারে
//! এবং সবাই প্রয়োজনে সেই ডেটা **মিউটেট** করতে পারে (Single-threaded পরিবেশে)।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Doubly Linked List, Mutable Graph (Adjacency List), এবং LRU Cache-এর মতো স্ট্রাকচার বানাতে।
//! - Observer/Subscriber প্যাটার্ন যেখানে একাধিক অবজেক্ট একটি shared state আপডেট করে।
//!
//! ## Complexity:
//! - প্রতিটি অ্যাক্সেস: `Rc` deref O(1) + `RefCell` borrow flag check O(1)।

use std::cell::RefCell;
use std::rc::Rc;

/// একটি শেয়ার্ড ব্যাংক অ্যাকাউন্ট (যার একাধিক কার্ড/মালিক থাকতে পারে)।
#[derive(Debug)]
struct SharedAccount {
    owner_names: Vec<String>,
    balance: i64,
}

impl SharedAccount {
    fn deposit(&mut self, amount: i64) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: i64) -> Result<(), &'static str> {
        if self.balance >= amount {
            self.balance -= amount;
            Ok(())
        } else {
            Err("অপর্যাপ্ত ব্যালেন্স")
        }
    }
}

/// Directed Graph-এর একটি নোড যা নিজের প্রতিবেশীদের তালিকা মিউটেট করতে পারে।
#[derive(Debug)]
struct GraphNode {
    label: &'static str,
    neighbors: Vec<Rc<RefCell<GraphNode>>>,
}

impl GraphNode {
    fn new(label: &'static str) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            label,
            neighbors: Vec::new(),
        }))
    }
}

fn main() {
    // ১. শেয়ার্ড ব্যাংক অ্যাকাউন্ট উদাহরণ
    let joint_account = Rc::new(RefCell::new(SharedAccount {
        owner_names: vec!["আরিফ".into(), "সারা".into()],
        balance: 1000,
    }));

    let arif_card = Rc::clone(&joint_account);
    let sara_card = Rc::clone(&joint_account);

    arif_card.borrow_mut().deposit(500);
    let _ = sara_card.borrow_mut().withdraw(300);

    println!(
        "ফাইনাল অ্যাকাউন্ট অবস্থা: {:?}, মালিকানা সংখ্যা: {}",
        joint_account.borrow(),
        Rc::strong_count(&joint_account)
    );

    // ২. DAG (Directed Acyclic Graph) তৈরি করা
    let a = GraphNode::new("A");
    let b = GraphNode::new("B");
    let c = GraphNode::new("C");

    // A -> B, A -> C, B -> C (কোনো cycle নেই!)
    a.borrow_mut().neighbors.push(Rc::clone(&b));
    a.borrow_mut().neighbors.push(Rc::clone(&c));
    b.borrow_mut().neighbors.push(Rc::clone(&c));

    println!(
        "Node {} এর প্রতিবেশী সংখ্যা: {}, Node {} এর strong_count: {}",
        a.borrow().label,
        a.borrow().neighbors.len(),
        c.borrow().label,
        Rc::strong_count(&c)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shared_account_mutations_across_owners() {
        let acc = Rc::new(RefCell::new(SharedAccount {
            owner_names: vec!["A".into()],
            balance: 200,
        }));
        let card2 = Rc::clone(&acc);

        acc.borrow_mut().deposit(300);
        assert!(card2.borrow_mut().withdraw(400).is_ok());
        assert_eq!(acc.borrow().balance, 100);
        assert!(card2.borrow_mut().withdraw(500).is_err());
    }

    #[test]
    fn test_dag_shared_node_count() {
        let root = GraphNode::new("Root");
        let leaf = GraphNode::new("Leaf");
        root.borrow_mut().neighbors.push(Rc::clone(&leaf));
        assert_eq!(Rc::strong_count(&leaf), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. সবচেয়ে বড় বিপদ: `Rc<RefCell<T>>` দিয়ে যদি A -> B এবং B -> A তৈরি করেন, তবে **Reference Cycle (Memory Leak)** হবে!
//    সমাধান: Cycle ভাঙার জন্য একদিকে `Weak<RefCell<T>>` ব্যবহার করুন।
// ২. `a.borrow_mut().neighbors.push(...)` করার সময় যদি ডানপাশে আবার `a.borrow()` করেন, তবে runtime panic হবে।
// ৩. Multi-threaded equivalent: `Rc<RefCell<T>>` এর সমতুল্য হলো `Arc<Mutex<T>>` বা `Arc<RwLock<T>>`।
