//! # Topic: Ownership & Borrowing Mini Project — Zero-Copy Text Index & Document Store
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! অধ্যায় ৩-এর সমস্ত কনসেপ্ট (Ownership, Move, Copy, Clone, Stack/Heap, `&T`, `&mut T`,
//! Slices, Struct Ownership/Lifetime Views, এবং Borrow Checker patterns) ব্যবহার করে
//! একটি মিনি ইন-মেমোরি **Search Index & Document Store** তৈরি করা।
//!
//! ## Architecture:
//! - `DocumentStore`: সমস্ত ডকুমেন্টের **Owner** (`Vec<Document>`) এবং inverted index (`HashMap<String, Vec<usize>>`)।
//! - `SearchHit<'a>`: সার্চের ফলাফল কোনো `String` কপি (clone) না করেই zero-copy `&'a str` slice রিটার্ন করে!

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Document {
    pub id: usize,
    pub title: String,
    pub body: String,
}

/// Zero-copy search result view: মূল DocumentStore-এর ভেতরের স্ট্রিং slice ধারণ করে।
#[derive(Debug, PartialEq)]
pub struct SearchHit<'a> {
    pub doc_id: usize,
    pub title: &'a str,
    pub snippet: &'a str,
}

pub struct DocumentStore {
    docs: Vec<Document>,
    inverted_index: HashMap<String, Vec<usize>>,
}

impl DocumentStore {
    pub fn new() -> Self {
        Self {
            docs: Vec::new(),
            inverted_index: HashMap::new(),
        }
    }

    /// `title` ও `body`-র ownership নিয়ে স্টোরে সংরক্ষণ করে এবং index আপডেট করে।
    pub fn add_document(&mut self, title: String, body: String) -> usize {
        let id = self.docs.len();

        // ইনডেক্সিং করার জন্য শব্দের slice পড়া হচ্ছে (`&body`, `&title` borrow করে)
        for token in title.split_whitespace().chain(body.split_whitespace()) {
            let normalized = token
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_ascii_lowercase();
            if normalized.is_empty() {
                continue;
            }

            // `.entry()` দিয়ে borrow checker conflict ছাড়াই insert/update
            let postings = self.inverted_index.entry(normalized).or_default();
            if postings.last() != Some(&id) {
                postings.push(id);
            }
        }

        // Ownership `self.docs`-এ move হয়ে গেল (কোনো অতিরিক্ত String কপি হয়নি)
        self.docs.push(Document { id, title, body });
        id
    }

    /// `&mut self` দিয়ে কোনো ডকুমেন্টের title নিরাপদে ইন-প্লেস আপডেট করে।
    pub fn rename_document(&mut self, doc_id: usize, new_title: &str) -> Result<(), &'static str> {
        let doc = self.docs.get_mut(doc_id).ok_or("Document ID পাওয়া যায়নি")?;
        doc.title.clear();
        doc.title.push_str(new_title);
        Ok(())
    }

    /// Zero-copy search: কোনো String clone না করে `Vec<SearchHit<'_>>` রিটার্ন করে!
    pub fn search(&self, query: &str) -> Vec<SearchHit<'_>> {
        let key = query.trim().to_ascii_lowercase();
        let Some(doc_ids) = self.inverted_index.get(&key) else {
            return Vec::new();
        };

        let mut hits = Vec::with_capacity(doc_ids.len());
        for &id in doc_ids {
            if let Some(doc) = self.docs.get(id) {
                let snippet = make_safe_snippet(&doc.body, 40);
                hits.push(SearchHit {
                    doc_id: doc.id,
                    title: &doc.title,
                    snippet,
                });
            }
        }
        hits
    }

    pub fn total_docs(&self) -> usize {
        self.docs.len()
    }
}

/// UTF-8 char boundary নিরাপদ রেখে প্রথম `max_bytes` পর্যন্ত snippet slice রিটার্ন করে।
fn make_safe_snippet(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn main() {
    let mut store = DocumentStore::new();

    store.add_document(
        String::from("Rust Ownership Guide"),
        String::from("Ownership and borrowing guarantee memory safety without a garbage collector."),
    );
    store.add_document(
        String::from("Google Systems Design"),
        String::from("Low latency backend services rely on zero-copy parsing and Rust safety."),
    );

    println!("Total documents stored: {}", store.total_docs());

    // Zero-copy সার্চ (hits `store`-কে immutably borrow করে রেখেছে)
    let hits = store.search("rust");
    println!("\nSearch results for 'rust':");
    for hit in &hits {
        println!("  [Doc #{}] {} -> \"{}...\"", hit.doc_id, hit.title, hit.snippet);
    }
    // এখানে `hits`-এর শেষ ব্যবহার হয়ে গেছে (NLL), তাই এখন `store` আবার mutate করা যাবে!

    store.rename_document(0, "Rust Ownership & Borrowing Masterclass").unwrap();
    let updated_hits = store.search("safety");
    println!("\nSearch results for 'safety' after rename:");
    for hit in &updated_hits {
        println!("  [Doc #{}] {}", hit.doc_id, hit.title);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_zero_copy_search() {
        let mut store = DocumentStore::new();
        let id0 = store.add_document("Intro".into(), "Rust ownership rules".into());
        let id1 = store.add_document("Advanced".into(), "Zero copy slices in Rust".into());

        let hits = store.search("Rust");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].doc_id, id0);
        assert_eq!(hits[1].doc_id, id1);
        assert_eq!(hits[0].title, "Intro");
    }

    #[test]
    fn test_rename_document() {
        let mut store = DocumentStore::new();
        let id = store.add_document("Old".into(), "rust body".into());
        assert!(store.rename_document(id, "New Title").is_ok());
        assert!(store.rename_document(99, "Fail").is_err());

        let hits = store.search("rust");
        assert_eq!(hits[0].title, "New Title");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Arena / Index-based Inverted Index: ডকুমেন্টগুলোর ownership `Vec<Document>`-এ রেখে
//    `HashMap`-এ কেবল `usize` ID রাখা হয়েছে — এতে `Rc`/`RefCell` ছাড়াই multi-index ও
//    zero-copy search পাওয়া যায়!
// 2. Lifetime-Bound Views in Production: `SearchHit<'a>` তখনই কাজ করে যখন consumer
//    `store`-কে modify না করে ফলাফল পড়ে। Async/multi-thread-এ পাঠাতে চাইলে `Arc<str>` ব্যবহার করুন।
