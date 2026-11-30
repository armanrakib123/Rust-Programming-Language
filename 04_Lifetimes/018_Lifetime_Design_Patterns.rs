//! # 018: Lifetime Design Patterns (লাইফটাইম ডিজাইন প্যাটার্নস)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! নতুন Rust ডেভেলপাররা প্রায়ই **Self-Referential Struct** (একই struct-এর এক field অন্য field-কে
//! borrow করে রাখা) বানানোর চেষ্টা করে Borrow Checker-এর সাথে যুদ্ধ করে ফেলেন!
//! Production সিস্টেমে কীভাবে Arena Allocation, Index-based Graphs, ও Scratch Buffers ব্যবহার করে
//! clean, lifetime-friendly আর্কিটেকচার তৈরি করা যায়—তা এখানে দেখানো হয়েছে।
//!
//! ## Core Concepts:
//! 1. **Index-based Handle Pattern**: `&'a Node`-এর বদলে `Vec<Node>`-এ রেখে `usize` বা newtype `NodeId(usize)`
//!    ব্যবহার করা (Graph, Tree, ECS-এ গোল্ড স্ট্যান্ডার্ড)।
//! 2. **External Owner + View Pattern**: Raw buffer আলাদা জায়গায় (owner) রেখে তার ওপর
//!    borrowed view (`Parser<'a>`) তৈরি করা—Self-referential struct এড়ানো।
//! 3. **Buffer Reuse Pattern**: লুপের বাইরে একটি `String`/`Vec` রেখে প্রতি iteration-এ `.clear()` করে ব্যবহার করা।

/// Pattern 1: Index-based Graph (Self-referential pointer বা `Rc<RefCell>` ছাড়াই নিরাপদ Graph!)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodeId(usize);

struct GraphNode {
    label: String,
    neighbors: Vec<NodeId>,
}

struct Graph {
    nodes: Vec<GraphNode>,
}

impl Graph {
    fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    fn add_node(&mut self, label: &str) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(GraphNode {
            label: label.to_string(),
            neighbors: Vec::new(),
        });
        id
    }

    fn add_edge(&mut self, from: NodeId, to: NodeId) {
        self.nodes[from.0].neighbors.push(to);
    }

    fn get_neighbors(&self, id: NodeId) -> Vec<&str> {
        self.nodes[id.0]
            .neighbors
            .iter()
            .map(|n| self.nodes[n.0].label.as_str())
            .collect()
    }
}

/// Pattern 2: Scratch Buffer Reuse (অপ্রয়োজনীয় allocation ও lifetime জটিলতা এড়ানো)
fn process_batches(batches: &[&str], scratch: &mut String) -> usize {
    let mut total_bytes = 0;
    for b in batches {
        scratch.clear(); // পূর্বের allocated capacity ধরে রেখে length 0 করে!
        scratch.push_str("PREFIX:");
        scratch.push_str(b);
        total_bytes += scratch.len();
    }
    total_bytes
}

fn main() {
    println!("=== 018: Lifetime Design Patterns ===");
    let mut g = Graph::new();
    let a = g.add_node("API_Gateway");
    let b = g.add_node("Auth_Service");
    let c = g.add_node("User_DB");
    g.add_edge(a, b);
    g.add_edge(b, c);
    println!("Neighbors of API_Gateway: {:?}", g.get_neighbors(a));

    let mut reusable_buf = String::with_capacity(64);
    let total = process_batches(&["req1", "req2", "req3"], &mut reusable_buf);
    println!("Total processed bytes with 1 allocation: {}", total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_based_graph() {
        let mut g = Graph::new();
        let n0 = g.add_node("A");
        let n1 = g.add_node("B");
        g.add_edge(n0, n1);
        g.add_edge(n1, n0); // Cycle-ও নিরাপদ, কোনো memory leak নেই!
        assert_eq!(g.get_neighbors(n0), vec!["B"]);
        assert_eq!(g.get_neighbors(n1), vec!["A"]);
    }

    #[test]
    fn test_buffer_reuse() {
        let mut buf = String::new();
        assert_eq!(process_batches(&["hi", "bye"], &mut buf), 9 + 10);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কেন Rust-এ Self-Referential Struct নিষিদ্ধ (safe Rust-এ)?
//    কারণ Rust-এ value move হলে তার মেমোরি ঠিকানা (stack address) বদলে যায় (`memcpy`), ফলে
//    struct-এর ভেতরের self-reference pointer-টি পুরনো invalid ঠিকানায় থেকে যেত!
//    (Async `Future`-এ এটি সমাধান করতে `Pin<P>` ব্যবহৃত হয়)।
// 2. FAANG System Design-এ Graph/Tree বাস্তবায়নের জন্য `NodeId(usize)` (Arena/SlotMap pattern)
//    `Rc<RefCell<Node>>`-এর চেয়ে অনেক দ্রুত (cache-friendly), leak-free (cycles হলেও!), ও সহজ।
