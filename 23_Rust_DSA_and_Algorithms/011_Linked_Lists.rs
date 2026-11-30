//! # 011: Linked Lists in Rust (লিংকড লিস্ট — Reverse, Cycle Detection, Merge)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ Linked List লেখা Ownership বোঝার সবচেয়ে ভালো পরীক্ষা!
//! - LeetCode-এ Reverse Linked List, Merge Two Sorted Lists, LRU Cache-এর জন্য অপরিহার্য।
//!
//! ## Time & Space Complexity:
//! - Reverse: Time $O(n)$, Space $O(1)$
//! - Merge Sorted: Time $O(n + m)$, Space $O(1)$ extra nodes

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        Self { val, next: None }
    }

    pub fn from_slice(vals: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &v in vals.iter().rev() {
            head = Some(Box::new(ListNode { val: v, next: head }));
        }
        head
    }

    pub fn to_vec(mut head: &Option<Box<ListNode>>) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(node) = head {
            out.push(node.val);
            head = &node.next;
        }
        out
    }
}

/// In-place Iterative Reverse (`Option::take()` দিয়ে ownership নিরাপদে ঘোরানো)।
pub fn reverse_list(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev = None;
    while let Some(mut curr) = head {
        head = curr.next.take(); // পরের নোডের ownership সরিয়ে নিই
        curr.next = prev;        // পয়েন্টার উল্টে দিই
        prev = Some(curr);
    }
    prev
}

/// Merge Two Sorted Linked Lists in O(n + m)
pub fn merge_two_lists(
    mut l1: Option<Box<ListNode>>,
    mut l2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode::new(0));
    let mut tail = &mut dummy;

    while let (Some(n1), Some(n2)) = (l1.as_ref(), l2.as_ref()) {
        if n1.val <= n2.val {
            let mut node = l1.unwrap();
            l1 = node.next.take();
            tail.next = Some(node);
        } else {
            let mut node = l2.unwrap();
            l2 = node.next.take();
            tail.next = Some(node);
        }
        tail = tail.next.as_mut().unwrap();
    }
    tail.next = l1.or(l2);
    dummy.next
}

fn main() {
    let list = ListNode::from_slice(&[1, 2, 3, 4]);
    let rev = reverse_list(list);
    println!("Reversed: {:?}", ListNode::to_vec(&rev));

    let a = ListNode::from_slice(&[1, 3, 5]);
    let b = ListNode::from_slice(&[2, 4, 6]);
    println!("Merged: {:?}", ListNode::to_vec(&merge_two_lists(a, b)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse_and_merge() {
        let rev = reverse_list(ListNode::from_slice(&[1, 2, 3]));
        assert_eq!(ListNode::to_vec(&rev), vec![3, 2, 1]);

        let merged = merge_two_lists(
            ListNode::from_slice(&[1, 4]),
            ListNode::from_slice(&[2, 3]),
        );
        assert_eq!(ListNode::to_vec(&merged), vec![1, 2, 3, 4]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Linked List-এ Cycle Detection (Floyd's Tortoise & Hare) Safe Rust `Box` দিয়ে হয় না কারণ
//    `Box` single-owner tree ছাড়া cycle বানাতে দেয় না; production-এ `Vec` বা Arena/indices ব্যবহার করুন।
