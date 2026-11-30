//! # 019: Trie & Disjoint Set Union (DSU / Union-Find)
//!
//! ## কেন এটি FAANG ও CP-এর জন্য গুরুত্বপূর্ণ:
//! - Autocomplete, Spell Checker, IP Routing (Longest Prefix Match) = **Trie**।
//! - Dynamic Connectivity, Kruskal's MST, Number of Islands II, Accounts Merge = **DSU**।
//!
//! ## Time & Space Complexity:
//! - Trie Insert/Search: Time $O(L)$ ($L$ = শব্দের দৈর্ঘ্য)
//! - DSU with Path Compression + Union by Rank: Time $O(\alpha(n)) \approx O(1)$ amortized

/// 1. Compact Prefix Trie (Lowercase ASCII a-z)
#[derive(Default)]
pub struct TrieNode {
    children: [Option<Box<TrieNode>>; 26],
    is_end: bool,
}

#[derive(Default)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn insert(&mut self, word: &str) {
        let mut cur = &mut self.root;
        for &b in word.as_bytes() {
            let idx = (b - b'a') as usize;
            cur = cur.children[idx].get_or_insert_with(|| Box::new(TrieNode::default()));
        }
        cur.is_end = true;
    }

    pub fn search(&self, word: &str) -> bool {
        self.find_node(word).is_some_and(|n| n.is_end)
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        self.find_node(prefix).is_some()
    }

    fn find_node(&self, s: &str) -> Option<&TrieNode> {
        let mut cur = &self.root;
        for &b in s.as_bytes() {
            let idx = (b - b'a') as usize;
            cur = cur.children[idx].as_deref()?;
        }
        Some(cur)
    }
}

/// 2. Disjoint Set Union (Path Compression + Union by Size)
pub struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    pub components: usize,
}

impl Dsu {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }

    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]]; // Path halving (iterative, stack-safe!)
            x = self.parent[x];
        }
        x
    }

    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.components -= 1;
        true
    }
}

fn main() {
    let mut trie = Trie::default();
    trie.insert("google");
    println!("search('google'): {}, starts_with('goo'): {}", trie.search("google"), trie.starts_with("goo"));

    let mut dsu = Dsu::new(5);
    dsu.union(0, 1);
    dsu.union(2, 3);
    dsu.union(1, 2);
    println!("Remaining connected components: {}", dsu.components);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trie_and_dsu() {
        let mut trie = Trie::default();
        trie.insert("apple");
        assert!(trie.search("apple"));
        assert!(!trie.search("app"));
        assert!(trie.starts_with("app"));

        let mut dsu = Dsu::new(4);
        assert!(dsu.union(0, 1));
        assert!(!dsu.union(0, 1));
        assert_eq!(dsu.components, 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. DSU-তে `HashMap<char, TrieNode>`-এর বদলে `[Option<Box<TrieNode>>; 26]` বা Arena (`Vec<Node>`)
//    ব্যবহার করলে cache locality দারুণ হয় এবং heap fragmentation কমে।
