//! # 014: Binary Search Trees (BST Validation, Kth Smallest, BST LCA)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - BST-এর In-order traversal সবসময় **Sorted Order** দেয় — এই ধর্ম দিয়ে Validate BST,
//!   Kth Smallest, এবং Range Sum BST $O(n)$ বা $O(h + k)$ সময়ে সমাধান করা যায়।
//!
//! ## Time & Space Complexity:
//! - Validate BST / Kth Smallest: Time $O(n)$ (বা early stop $O(h+k)$), Space $O(h)$

#[derive(Debug)]
pub struct BstNode {
    pub val: i64,
    pub left: Option<Box<BstNode>>,
    pub right: Option<Box<BstNode>>,
}

impl BstNode {
    pub fn insert(node: &mut Option<Box<BstNode>>, val: i64) {
        match node {
            None => {
                *node = Some(Box::new(BstNode { val, left: None, right: None }));
            }
            Some(n) if val < n.val => Self::insert(&mut n.left, val),
            Some(n) if val > n.val => Self::insert(&mut n.right, val),
            _ => {}
        }
    }
}

/// Range-bound পদ্ধতিতে BST Validation (int64 min/max বা Option<i64> দিয়ে overflow-safe!)
pub fn is_valid_bst(root: &Option<Box<BstNode>>) -> bool {
    fn check(node: &Option<Box<BstNode>>, min: Option<i64>, max: Option<i64>) -> bool {
        let Some(n) = node else { return true };
        if min.is_some_and(|m| n.val <= m) || max.is_some_and(|m| n.val >= m) {
            return false;
        }
        check(&n.left, min, Some(n.val)) && check(&n.right, Some(n.val), max)
    }
    check(root, None, None)
}

/// Iterative In-Order Traversal দিয়ে Kth Smallest (1-indexed) বের করা — O(h + k)
pub fn kth_smallest(root: &Option<Box<BstNode>>, mut k: usize) -> Option<i64> {
    let mut stack = Vec::new();
    let mut cur = root.as_deref();

    while cur.is_some() || !stack.is_empty() {
        while let Some(node) = cur {
            stack.push(node);
            cur = node.left.as_deref();
        }
        let node = stack.pop()?;
        k -= 1;
        if k == 0 {
            return Some(node.val);
        }
        cur = node.right.as_deref();
    }
    None
}

fn main() {
    let mut root = None;
    for v in [5, 3, 7, 2, 4, 6, 8] {
        BstNode::insert(&mut root, v);
    }
    println!("Is valid BST? {}", is_valid_bst(&root));
    println!("3rd smallest: {:?}", kth_smallest(&root, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bst_ops() {
        let mut root = None;
        for v in [5, 1, 8, 4, 9] {
            BstNode::insert(&mut root, v);
        }
        assert!(is_valid_bst(&root));
        assert_eq!(kth_smallest(&root, 2), Some(4));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Validate BST-তে শুধু `left.val < node.val < right.val` চেক করা মারাত্মক ভুল!
//    পুরো left subtree-র সর্বোচ্চ মান অবশ্যই `node.val`-এর ছোট হতে হবে (`min`/`max` bound)।
