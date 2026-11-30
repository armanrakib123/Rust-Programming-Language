//! # 016: Graph Algorithms (BFS, Topological Sort, Dijkstra's Shortest Path)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Google ইন্টারভিউয়ে Graph সবচেয়ে গুরুত্বপূর্ণ অধ্যায় (Shortest Path, Course Schedule / DAG
//!   Topological Sort, Grid BFS, Bipartite Check)।
//!
//! ## Time & Space Complexity:
//! - Kahn's Topological Sort: Time $O(V + E)$, Space $O(V + E)$
//! - Dijkstra (BinaryHeap): Time $O((V + E) \log V)$, Space $O(V + E)$

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// 1. Kahn's Algorithm (BFS Topological Sort) — Cycle থাকলে `None` ফেরত দেয়!
pub fn topological_sort(num_nodes: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut adj = vec![Vec::new(); num_nodes];
    let mut indegree = vec![0usize; num_nodes];
    for &(u, v) in edges {
        adj[u].push(v);
        indegree[v] += 1;
    }

    let mut q = VecDeque::new();
    for (i, &deg) in indegree.iter().enumerate() {
        if deg == 0 {
            q.push_back(i);
        }
    }

    let mut order = Vec::with_capacity(num_nodes);
    while let Some(u) = q.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                q.push_back(v);
            }
        }
    }
    if order.len() == num_nodes { Some(order) } else { None }
}

/// 2. Dijkstra's Shortest Path (Non-negative weights)
pub fn dijkstra(n: usize, adj: &[Vec<(usize, u64)>], src: usize) -> Vec<u64> {
    let mut dist = vec![u64::MAX; n];
    let mut pq = BinaryHeap::new();
    dist[src] = 0;
    pq.push(Reverse((0u64, src)));

    while let Some(Reverse((d, u))) = pq.pop() {
        if d > dist[u] {
            continue; // Stale entry skip করি (lazy deletion)
        }
        for &(v, w) in &adj[u] {
            let nd = d.saturating_add(w);
            if nd < dist[v] {
                dist[v] = nd;
                pq.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

fn main() {
    println!("Topo order: {:?}", topological_sort(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]));

    let adj = vec![
        vec![(1, 4), (2, 1)],
        vec![(3, 1)],
        vec![(1, 2), (3, 5)],
        vec![],
    ];
    println!("Dijkstra from 0: {:?}", dijkstra(4, &adj, 0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topo_and_dijkstra() {
        assert_eq!(topological_sort(2, &[(0, 1), (1, 0)]), None); // Cycle detected
        let adj = vec![vec![(1, 4), (2, 1)], vec![(3, 1)], vec![(1, 2), (3, 5)], vec![]];
        assert_eq!(dijkstra(4, &adj, 0), vec![0, 3, 1, 4]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Dijkstra-তে `if d > dist[u] { continue; }` না লিখলে stale entry-র জন্য $O(E^2)$ পর্যন্ত
//    সময় লেগে যেতে পারে! এবং মনে রাখবেন: Negative edge থাকলে Bellman-Ford লাগে, Dijkstra নয়।
