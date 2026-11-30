//! # 013: Binary Trees (বাইনারি ট্রি — DFS, BFS, Diameter, LCA)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Google ইন্টারভিউয়ের সবচেয়ে বেশি আসা টপিকের একটি হলো Binary Tree (Invert, Max Depth,
//!   Level Order Traversal, Diameter, Lowest Common Ancestor)।
//!
//! ## Time & Space Complexity:
//! - Time: $O(n)$ (প্রতিটি নোড একবার ভিজিট), Space: $O(h)$ (tree height) বা BFS-এ $O(w)$

use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    pub fn node(val: i32, left: Option<Box<TreeNode>>, right: Option<Box<TreeNode>>) -> Option<Box<TreeNode>> {
        Some(Box::new(TreeNode { val, left, right }))
    }
}

/// Level-Order Traversal (BFS using `VecDeque`)
pub fn level_order(root: &Option<Box<TreeNode>>) -> Vec<Vec<i32>> {
    let mut levels = Vec::new();
    let Some(r) = root else { return levels };
    let mut q = VecDeque::new();
    q.push_back(r.as_ref());

    while !q.is_empty() {
        let size = q.len();
        let mut level = Vec::with_capacity(size);
        for _ in 0..size {
            let cur = q.pop_front().unwrap();
            level.push(cur.val);
            if let Some(l) = &cur.left {
                q.push_back(l.as_ref());
            }
            if let Some(r) = &cur.right {
                q.push_back(r.as_ref());
            }
        }
        levels.push(level);
    }
    levels
}

/// Diameter of Binary Tree (যেকোনো দুটি নোডের মধ্যে দীর্ঘতম পথের edge সংখ্যা) — O(n) DFS
pub fn diameter_of_tree(root: &Option<Box<TreeNode>>) -> i32 {
    fn height(node: &Option<Box<TreeNode>>, best: &mut i32) -> i32 {
        let Some(n) = node else { return 0 };
        let lh = height(&n.left, best);
        let rh = height(&n.right, best);
        *best = (*best).max(lh + rh);
        1 + lh.max(rh)
    }
    let mut best = 0;
    height(root, &mut best);
    best
}

fn main() {
    let tree = TreeNode::node(
        1,
        TreeNode::node(2, TreeNode::node(4, None, None), TreeNode::node(5, None, None)),
        TreeNode::node(3, None, None),
    );
    println!("Level order: {:?}", level_order(&tree));
    println!("Diameter: {}", diameter_of_tree(&tree));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_bfs_and_diameter() {
        let tree = TreeNode::node(
            1,
            TreeNode::node(2, TreeNode::node(4, None, None), TreeNode::node(5, None, None)),
            TreeNode::node(3, None, None),
        );
        assert_eq!(level_order(&tree), vec![vec![1], vec![2, 3], vec![4, 5]]);
        assert_eq!(diameter_of_tree(&tree), 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. LeetCode Rust সমস্যায় `Option<Rc<RefCell<TreeNode>>>` থাকে; নিজস্ব কোডে শুধু read/insert
//    করলে `Option<Box<TreeNode>>` অনেক সহজ, দ্রুত ও ergonomic।
