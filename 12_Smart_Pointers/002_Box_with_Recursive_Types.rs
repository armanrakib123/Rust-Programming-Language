//! # 002: Box with Recursive Types (রিকার্সিভ ডেটা স্ট্রাকচার ও Indirection)
//!
//! Rust কম্পাইলারকে compile-time-এ প্রতিটি টাইপের সঠিক byte size জানতে হয়।
//! সরাসরি `enum List { Cons(i32, List), Nil }` লিখলে infinite size-এর কারণে compile error (`E0072`) হয়।
//! `Box<List>` ব্যবহার করলে size সবসময় একটি pointer-এর সমান (8 bytes) হয়, তাই recursive type সম্ভব হয়।
//!
//! ## কেন এটি FAANG/Google/CP-এর জন্য গুরুত্বপূর্ণ?
//! - Linked List, Binary Search Tree (BST), Trie, এবং AST (Abstract Syntax Tree) তৈরিতে অপরিহার্য।
//! - Recursion বনাম iterative `Drop` নিয়ে memory safety-র গভীর ধারণা যাচাই করা হয়।
//!
//! ## Complexity:
//! - Linked List Prepend: O(1) time, O(1) extra space।
//! - BST Insert / Search (balanced): O(log n) average, O(n) worst-case।

/// `Box` ব্যবহার করে একটি Singly Linked List (Cons List)।
#[derive(Debug, PartialEq)]
enum List<T> {
    Cons(T, Box<List<T>>),
    Nil,
}

impl<T> List<T> {
    /// খালি লিস্ট তৈরি করে।
    fn new() -> Self {
        List::Nil
    }

    /// সামনে নতুন উপাদান যোগ করে — O(1) সময়।
    fn prepend(self, value: T) -> Self {
        List::Cons(value, Box::new(self))
    }

    /// লিস্টের দৈর্ঘ্য গণনা করে (iterative পদ্ধতিতে যাতে Stack Overflow না হয়)।
    fn len(&self) -> usize {
        let mut count = 0;
        let mut current = self;
        while let List::Cons(_, next) = current {
            count += 1;
            current = next; // Deref coercion: &Box<List<T>> -> &List<T>
        }
        count
    }
}

/// `Option<Box<Node>>` ব্যবহার করে একটি Binary Search Tree (BST) নোড।
/// Rust-এ null না থাকায় `Option<Box<Node>>` হলো idiomatic nullable pointer (Null Pointer Optimization পায়!)।
#[derive(Debug)]
struct TreeNode {
    val: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

impl TreeNode {
    fn new(val: i32) -> Self {
        Self {
            val,
            left: None,
            right: None,
        }
    }

    /// BST-তে নতুন মান ইনসার্ট করে।
    fn insert(&mut self, value: i32) {
        if value < self.val {
            match &mut self.left {
                Some(left_child) => left_child.insert(value),
                None => self.left = Some(Box::new(TreeNode::new(value))),
            }
        } else if value > self.val {
            match &mut self.right {
                Some(right_child) => right_child.insert(value),
                None => self.right = Some(Box::new(TreeNode::new(value))),
            }
        }
        // ডুপ্লিকেট মান ইগনোর করা হলো
    }

    /// মানটি BST-তে আছে কিনা খুঁজে দেখে।
    fn contains(&self, target: i32) -> bool {
        if target == self.val {
            true
        } else if target < self.val {
            self.left.as_ref().map_or(false, |node| node.contains(target))
        } else {
            self.right.as_ref().map_or(false, |node| node.contains(target))
        }
    }
}

fn main() {
    // Linked List ডেমো
    let list = List::new().prepend(30).prepend(20).prepend(10);
    println!("Linked List: {:?}, Length: {}", list, list.len());

    // Null Pointer Optimization (NPO) যাচাই:
    // Option<Box<TreeNode>> এর সাইজও মাত্র 8 bytes (None কে 0x0 হিসেবে encode করা হয়)!
    println!(
        "Option<Box<TreeNode>> সাইজ: {} bytes, Box<TreeNode> সাইজ: {} bytes",
        std::mem::size_of::<Option<Box<TreeNode>>>(),
        std::mem::size_of::<Box<TreeNode>>()
    );

    // BST ডেমো
    let mut root = TreeNode::new(50);
    for val in [30, 70, 20, 40, 60, 80] {
        root.insert(val);
    }
    println!("BST contains 40? {}", root.contains(40));
    println!("BST contains 99? {}", root.contains(99));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cons_list_length_and_empty() {
        let empty: List<i32> = List::new();
        assert_eq!(empty.len(), 0);

        let list = empty.prepend(1).prepend(2).prepend(3);
        assert_eq!(list.len(), 3);
    }

    #[test]
    fn test_bst_insert_and_search() {
        let mut tree = TreeNode::new(10);
        tree.insert(5);
        tree.insert(15);
        tree.insert(5); // ডুপ্লিকেট হ্যান্ডলিং

        assert!(tree.contains(10));
        assert!(tree.contains(5));
        assert!(tree.contains(15));
        assert!(!tree.contains(12));
    }

    #[test]
    fn test_null_pointer_optimization() {
        assert_eq!(
            std::mem::size_of::<Option<Box<i32>>>(),
            std::mem::size_of::<Box<i32>>()
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Null Pointer Optimization (NPO): `Box<T>` কখনো null হয় না, তাই `Option<Box<T>>` কোনো extra tag byte নেয় না!
// ২. খুব গভীর Linked List (যেমন ১ লক্ষ node) default `Drop` করলে recursive drop-এর কারণে Stack Overflow হতে পারে!
//    সমাধান: কাস্টম `Drop` trait লিখে iterative loop-এ node গুলো `take()` করে free করা।
// ৩. ইন্টারভিউতে Singly Linked List-এর চেয়ে `Vec` প্রায়ই cache locality-র কারণে দ্রুত—তা উল্লেখ করা উচিত।
