//! # 016_Connection_Pooling: Connection Pooling (নেটওয়ার্ক কানেকশন পুলিং আর্কিটেকচার)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - বারবার TCP/TLS হ্যান্ডশেকের ল্যাটেন্সি বাঁচাতে কানেকশন পুলিং করা।
//!
use std::collections::VecDeque;
use std::sync::Mutex;

pub struct ConnectionPool<T> {
    available: Mutex<VecDeque<T>>,
    max_size: usize,
}

impl<T> ConnectionPool<T> {
    pub fn new(max_size: usize) -> Self {
        Self { available: Mutex::new(VecDeque::new()), max_size }
    }
    pub fn release(&self, conn: T) {
        let mut q = self.available.lock().unwrap();
        if q.len() < self.max_size {
            q.push_back(conn);
        }
    }
}

fn main() {
    let pool: ConnectionPool<String> = ConnectionPool::new(10);
    pool.release("conn_1".into());
    println!("Connection pool active.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কানেকশন পুল সাইজ এবং আইডল কানেকশন টাইমআউট অপ্টিমাইজেশন।
