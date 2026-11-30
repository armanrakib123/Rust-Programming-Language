//! # 020: Collections Mini Project — In-Memory Inverted Search Index & Log Analyzer
//!
//! এই মিনি প্রজেক্টে আমরা `String`, `&str`, `Vec`, `HashMap`, `HashSet`, এবং `BTreeMap` একসাথে ব্যবহার করে
//! একটি **In-Memory Search Engine / Inverted Index** তৈরি করব (যেমন Elasticsearch বা Google Search-এর মূল ভিত্তি)।
//!
//! ## কী কী শিখব এই প্রজেক্টে?
//! - Text tokenization & normalization (`String`, `chars`, `to_ascii_lowercase`)।
//! - Inverted Index: `HashMap<String, HashSet<usize>>` (কোন শব্দ কোন document ID-তে আছে)।
//! - Document Store: `Vec<String>`।
//! - Top-K Term Frequency Ranking: `BTreeMap` / `Vec` sorting।

use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Default)]
pub struct SearchEngine {
    // doc_id -> মূল document text
    documents: Vec<String>,
    // normalized word -> যেসব doc_id-তে শব্দটি আছে
    inverted_index: HashMap<String, HashSet<usize>>,
    // word -> মোট কতবার সব document মিলিয়ে এসেছে
    term_frequency: BTreeMap<String, usize>,
}

impl SearchEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Tokenizer: punctuation বাদ দিয়ে lowercase শব্দে রূপান্তর করে
    fn tokenize(text: &str) -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|token| !token.is_empty())
            .map(|token| token.to_ascii_lowercase())
            .collect()
    }

    /// নতুন document index করে এবং doc_id ফেরত দেয়
    pub fn add_document(&mut self, content: &str) -> usize {
        let doc_id = self.documents.len();
        self.documents.push(content.to_string());

        for token in Self::tokenize(content) {
            *self.term_frequency.entry(token.clone()).or_insert(0) += 1;
            self.inverted_index
                .entry(token)
                .or_insert_with(HashSet::new)
                .insert(doc_id);
        }
        doc_id
    }

    /// Single-keyword search: O(1) average lookup
    pub fn search_word(&self, query: &str) -> Vec<(usize, &str)> {
        let normalized = query.trim().to_ascii_lowercase();
        let Some(doc_ids) = self.inverted_index.get(&normalized) else {
            return Vec::new();
        };

        let mut results: Vec<(usize, &str)> = doc_ids
            .iter()
            .map(|&id| (id, self.documents[id].as_str()))
            .collect();
        // Deterministic output-এর জন্য doc_id অনুযায়ী sort
        results.sort_by_key(|&(id, _)| id);
        results
    }

    /// Multi-word AND Search (Intersection of HashSets)
    pub fn search_all(&self, query: &str) -> Vec<(usize, &str)> {
        let tokens = Self::tokenize(query);
        if tokens.is_empty() {
            return Vec::new();
        }

        let mut sets: Vec<&HashSet<usize>> = Vec::with_capacity(tokens.len());
        for t in &tokens {
            match self.inverted_index.get(t) {
                Some(set) => sets.push(set),
                None => return Vec::new(), // একটি শব্দও না থাকলে AND query খালি হবে
            }
        }

        // Optimization: সবচেয়ে ছোট Set দিয়ে intersection শুরু করলে দ্রুত হয়!
        sets.sort_by_key(|s| s.len());
        let first = sets[0];
        let mut matched_ids: Vec<usize> = first
            .iter()
            .copied()
            .filter(|id| sets[1..].iter().all(|s| s.contains(id)))
            .collect();

        matched_ids.sort_unstable();
        matched_ids
            .into_iter()
            .map(|id| (id, self.documents[id].as_str()))
            .collect()
    }

    /// সবচেয়ে বেশি ব্যবহৃত top K শব্দ বের করে
    pub fn top_terms(&self, k: usize) -> Vec<(&str, usize)> {
        let mut pairs: Vec<(&str, usize)> = self
            .term_frequency
            .iter()
            .map(|(word, &cnt)| (word.as_str(), cnt))
            .collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        pairs.truncate(k);
        pairs
    }
}

fn main() {
    let mut engine = SearchEngine::new();
    engine.add_document("Rust ensures memory safety without garbage collection.");
    engine.add_document("Google uses Rust and Go for high performance systems.");
    engine.add_document("Memory safety and zero cost abstractions make Rust shine.");

    println!("Search 'rust': {:?}", engine.search_word("Rust"));
    println!("AND Search 'rust safety': {:?}", engine.search_all("rust safety"));
    println!("Top 3 terms: {:?}", engine.top_terms(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_and_query_optimization() {
        let mut engine = SearchEngine::new();
        let d0 = engine.add_document("Fast Rust server");
        let _d1 = engine.add_document("Fast Python script");
        let d2 = engine.add_document("Safe Rust server");

        let single = engine.search_word("rust");
        assert_eq!(single.len(), 2);

        let and_res = engine.search_all("rust server");
        assert_eq!(and_res, vec![(d0, "Fast Rust server"), (d2, "Safe Rust server")]);

        assert!(engine.search_all("rust nonexistent").is_empty());
    }

    #[test]
    fn test_top_terms() {
        let mut engine = SearchEngine::new();
        engine.add_document("rust rust go");
        engine.add_document("rust c++");
        let top = engine.top_terms(2);
        assert_eq!(top[0], ("rust", 3));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Query Optimization: Multi-term AND search-এ সবসময় **সবচেয়ে ছোট posting list (HashSet)**-এর ওপর
//    iterate করে বাকিগুলোতে `.contains()` চেক করুন—Search Engine-এ এটি একটি বাস্তব প্রোডাকশন অপ্টিমাইজেশন!
// 2. এখানে `term` string-টি দুইবার store না করে `Arc<str>` বা String Interner ব্যবহার করলে memory আরও অর্ধেক কমানো যায়।
// 3. Real-world search-এ Unicode case folding ও stemming (যেমন "running" -> "run") যোগ করা হয়।
