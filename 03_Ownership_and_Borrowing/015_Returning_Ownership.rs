//! # Topic: Returning Ownership (ফাংশন থেকে ওনারশিপ রিটার্ন করা)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - ফাংশনের ভেতরে তৈরি হওয়া Heap-allocated ডেটা (`String`, `Vec`, `Box`) caller-কে
//!   দিতে হলে ownership রিটার্ন করতে হয় (move-out)।
//! - Return Value Optimization (RVO) ও move semantics-এর কারণে বড় struct বা `Vec`
//!   রিটার্ন করলে deep copy হয় না — কেবল Stack pointer/header move হয় (O(1))।
//!
//! ## Core Concepts:
//! - Factory functions: নতুন owned value তৈরি করে রিটার্ন করা।
//! - Pass-through ownership: `fn modify(mut s: String) -> String` (তবে `&mut String` সাধারণত ভালো)।
//! - Tuple return: `(String, usize)` দিয়ে ownership ও metadata একসাথে ফেরত দেওয়া।

/// Factory function: Heap-এ একটি নতুন `Vec<i32>` তৈরি করে caller-কে ownership দেয়।
pub fn generate_fibonacci(n: usize) -> Vec<u64> {
    let mut seq = Vec::with_capacity(n);
    if n == 0 {
        return seq;
    }
    seq.push(0);
    if n == 1 {
        return seq;
    }
    seq.push(1);

    for i in 2..n {
        let next = seq[i - 1] + seq[i - 2];
        seq.push(next);
    }
    seq // Ownership move হয়ে caller-এর কাছে যাচ্ছে (Heap buffer কপি হচ্ছে না!)
}

/// Ownership নিয়ে প্রক্রিয়াজাত করে Tuple হিসেবে ownership ফেরত দেয়।
pub fn append_and_measure(mut buf: String, suffix: &str) -> (String, usize) {
    buf.push_str(suffix);
    let len = buf.len();
    (buf, len)
}

/// Chainable Fluent Builder Pattern (`mut self -> Self`)।
#[derive(Debug, PartialEq)]
pub struct QueryBuilder {
    table: String,
    limit: Option<usize>,
}

impl QueryBuilder {
    pub fn new(table: &str) -> Self {
        Self {
            table: table.to_string(),
            limit: None,
        }
    }

    // `mut self` নিয়ে ownership ফেরত দিচ্ছে যাতে method chaining করা যায়
    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    pub fn build(self) -> String {
        match self.limit {
            Some(l) => format!("SELECT * FROM {} LIMIT {}", self.table, l),
            None => format!("SELECT * FROM {}", self.table),
        }
    }
}

fn main() {
    let fib = generate_fibonacci(8);
    println!("Fibonacci (8): {:?}", fib);

    let s1 = String::from("Hello");
    let (s2, len) = append_and_measure(s1, ", World!");
    println!("Returned String: '{}' (len={})", s2, len);

    // Method chaining with returning ownership
    let sql = QueryBuilder::new("users").limit(25).build();
    println!("Built SQL: {}", sql);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_fibonacci() {
        assert_eq!(generate_fibonacci(0), Vec::<u64>::new());
        assert_eq!(generate_fibonacci(6), vec![0, 1, 1, 2, 3, 5]);
    }

    #[test]
    fn test_query_builder() {
        assert_eq!(
            QueryBuilder::new("orders").limit(10).build(),
            "SELECT * FROM orders LIMIT 10"
        );
        assert_eq!(QueryBuilder::new("logs").build(), "SELECT * FROM logs");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Return Ownership vs `&mut` Parameter: কেবল metadata রিটার্ন করতে হলে ফাংশনে
//    `s: String` নিয়ে `(String, usize)` ফেরত দেওয়া অপ্রয়োজনীয়; তার চেয়ে `s: &str -> usize`
//    বা `s: &mut String -> usize` অনেক বেশি ergonomic।
// 2. Builder Pattern Trade-off: `mut self -> Self` (consuming builder) বনাম `&mut self -> &mut Self`:
//    consuming builder-এ move হয় কিন্তু `let q = QueryBuilder::new(...).limit(10).build();`
//    এক লাইনে সুন্দরভাবে কাজ করে; `&mut self` রেফারেন্স রিটার্ন করলে intermediate `let mut` লাগে।
