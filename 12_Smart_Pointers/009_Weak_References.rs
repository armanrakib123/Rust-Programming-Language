//! # 009: Weak<T> References (দুর্বল রেফারেন্স ও মালিকানাহীন লিংক)
//!
//! `Weak<T>` হলো `Rc<T>`-এর একটি non-owning রেফারেন্স। এটি ডেটার মালিকানা দাবি করে না,
//! তাই `Weak<T>` জীবিত থাকলেও ভেতরের ডেটা `Drop` হয়ে যেতে পারে যখন সব `Rc<T>` (strong references) শেষ হয়।
//! ডেটা অ্যাক্সেস করতে হলে `weak.upgrade()` কল করতে হয়, যা `Option<Rc<T>>` রিটার্ন করে।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Tree-তে Child -> Parent pointer (Parent owns Child via `Rc`, Child points to Parent via `Weak`)।
//! - In-memory Cache বা Observer List যেখানে ক্রেতা মারা গেলে observer list-ও যেন মেমরি আটকে না রাখে।
//!
//! ## Complexity:
//! - `Rc::downgrade(&rc)`: O(1) — শুধু `weak_count` বাড়ায়।
//! - `weak.upgrade()`: O(1) — `strong_count > 0` হলে নতুন `Rc<T>` দেয়, নাহলে `None`।

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct TreeNode {
    name: String,
    // Parent child-এর মালিক (Strong)
    children: RefCell<Vec<Rc<TreeNode>>>,
    // Child parent-এর মালিক নয় (Weak) — Cycle ঠেকাতে!
    parent: RefCell<Weak<TreeNode>>,
}

impl TreeNode {
    fn new(name: &str) -> Rc<Self> {
        Rc::new(Self {
            name: name.to_string(),
            children: RefCell::new(Vec::new()),
            parent: RefCell::new(Weak::new()),
        })
    }

    fn add_child(parent: &Rc<Self>, child: &Rc<Self>) {
        // Parent থেকে Child-এ strong link
        parent.children.borrow_mut().push(Rc::clone(child));
        // Child থেকে Parent-এ weak link
        *child.parent.borrow_mut() = Rc::downgrade(parent);
    }

    fn parent_name(&self) -> Option<String> {
        // `upgrade()` করলে যদি parent এখনো মেমরিতে বেঁচে থাকে তবে `Some(Rc<TreeNode>)` দেবে
        self.parent.borrow().upgrade().map(|p| p.name.clone())
    }
}

impl Drop for TreeNode {
    fn drop(&mut self) {
        println!(">>> TreeNode '{}' drop হয়েছে", self.name);
    }
}

fn main() {
    let leaf = TreeNode::new("পাতা (Leaf)");
    println!(
        "শুরুতে leaf -> strong={}, weak={}, parent={:?}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
        leaf.parent_name()
    );

    {
        let branch = TreeNode::new("ডাল (Branch)");
        TreeNode::add_child(&branch, &leaf);

        println!(
            "Scope-এর ভেতর branch -> strong={}, weak={}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        println!(
            "Scope-এর ভেতর leaf-এর parent: {:?}",
            leaf.parent_name()
        );
    } // এখানে `branch` scope থেকে বের হয়! Strong count 0 হওয়ায় `branch` drop হয় (যদিও leaf তার weak ref ধরে রেখেছে!)

    println!(
        "Branch drop হওয়ার পর leaf-এর parent: {:?}",
        leaf.parent_name() // এখন `None` হবে! কোনো Dangling Pointer বা Use-After-Free নেই!
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weak_upgrade_becomes_none_after_parent_drop() {
        let child = TreeNode::new("child");
        {
            let parent = TreeNode::new("parent");
            TreeNode::add_child(&parent, &child);
            assert_eq!(child.parent_name().as_deref(), Some("parent"));
            assert_eq!(Rc::weak_count(&parent), 1);
        }
        // Parent মারা গেছে, তাই upgrade() নিরাপদে None দেবে
        assert_eq!(child.parent_name(), None);
    }

    #[test]
    fn test_weak_default_is_empty() {
        let weak: Weak<i32> = Weak::new();
        assert!(weak.upgrade().is_none());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. ইন্টারভিউ প্রশ্ন: Rust কি Memory Leak থেকে ১০০% সুরক্ষা দেয়?
//    উত্তর: না! Rust Use-After-Free ও Data Race থেকে ১০০% সুরক্ষা দেয়, কিন্তু `Rc` cycle বা `mem::forget`
//    দিয়ে Memory Leak হওয়া সম্ভব (leak-কে Rust-এ "safe" ধরা হয় কারণ এটি UB নয়)।
// ২. `Weak::upgrade()` সফল হলে যে `Rc<T>` পাওয়া যায়, সেটি অস্থায়ীভাবে `strong_count` ১ বাড়ায়,
//    ফলে আপনি সেই ব্লকের ভেতর নিশ্চিন্তে ডেটা ব্যবহার করতে পারেন—মাঝপথে ডেটা free হবে না।
// ৩. Multi-threaded কোডে `std::sync::Weak<T>` (`Arc::downgrade`) একইভাবে কাজ করে।
