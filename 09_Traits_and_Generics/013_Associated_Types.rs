//! # 013: Associated Types (অ্যাসোসিয়েটেড টাইপস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Standard library-র `Iterator`, `Deref`, `Add`, `Future` — সবগুলোতে Associated Type ব্যবহৃত হয়েছে।
//! - Generic trait (`Trait<T>`) আর Associated Type (`type Item;`) কখন ব্যবহার করবেন, এটি Rust-এর
//!   সবচেয়ে জনপ্রিয় সিনিয়র-লেভেল ইন্টারভিউ প্রশ্ন।
//!
//! ## Core Concepts:
//! - **Generic Trait `Trait<T>`**: একই struct-এ বিভিন্ন `T`-এর জন্য একাধিকবার implement করা যায় (যেমন `From<i32>`, `From<String>`)।
//! - **Associated Type `type Item;`**: প্রতিটি struct-এর জন্য ঠিক একটিই `impl` থাকবে এবং কল করার সময় type annotation লাগে না।

/// একটি Generic Graph trait যেখানে Node এবং Edge-এর টাইপ implementor নির্ধারণ করবে।
pub trait Graph {
    type Node;
    type Edge;

    fn has_edge(&self, from: &Self::Node, to: &Self::Node) -> bool;
    fn neighbors(&self, node: &Self::Node) -> Vec<Self::Node>;
}

/// Adjacency list ভিত্তিক একটি সহজ Directed Graph।
pub struct AdjacencyGraph {
    edges: Vec<(usize, usize)>,
}

impl Graph for AdjacencyGraph {
    type Node = usize;
    type Edge = (usize, usize);

    fn has_edge(&self, from: &usize, to: &usize) -> bool {
        self.edges.iter().any(|(u, v)| u == from && v == to)
    }

    fn neighbors(&self, node: &usize) -> Vec<usize> {
        self.edges
            .iter()
            .filter_map(|&(u, v)| if u == *node { Some(v) } else { None })
            .collect()
    }
}

/// Associated type-সহ generic ফাংশন (caller-কে type parameter specify করতে হয় না)।
pub fn count_neighbors<G: Graph>(graph: &G, node: &G::Node) -> usize {
    graph.neighbors(node).len()
}

fn main() {
    let g = AdjacencyGraph {
        edges: vec![(0, 1), (0, 2), (1, 2)],
    };
    println!("0 -> 2 edge exists? {}", g.has_edge(&0, &2));
    println!("Neighbors of 0: {:?}", g.neighbors(&0));
    println!("Out-degree of 0: {}", count_neighbors(&g, &0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_associated_type_graph() {
        let g = AdjacencyGraph {
            edges: vec![(1, 2), (1, 3)],
        };
        assert!(g.has_edge(&1, &2));
        assert!(!g.has_edge(&2, &1));
        assert_eq!(count_neighbors(&g, &1), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. নিয়ম: "একটি টাইপের জন্য trait-এর একাধিক implementation লাগলে Generic `<T>` ব্যবহার করুন;
//    আর একটি টাইপের জন্য কেবল একটিই স্বাভাবিক implementation হলে Associated Type ব্যবহার করুন।"
// 2. Associated types ergonomic API তৈরি করে কারণ generic parameters ফাংশন সিগনেচারে বারবার লিখতে হয় না।
