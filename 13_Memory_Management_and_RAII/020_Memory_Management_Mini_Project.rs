//! # 020: Memory Management Mini Project — Typed Arena Allocator & RAII Pool
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! Graph, AST, বা Game entities-এর জন্য আলাদা আলাদা হাজারো `Box::new` না করে একটি
//! **Typed Chunk Arena + Object Pool with RAII Return Guard** তৈরি করা।

use std::ops::{Deref, DerefMut};

/// সহজ Index-based Typed Arena: Cache-friendly contiguous memory + O(1) allocation!
pub struct Arena<T> {
    items: Vec<T>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle(usize);

impl<T> Arena<T> {
    pub fn with_capacity(cap: usize) -> Self {
        Self { items: Vec::with_capacity(cap) }
    }

    pub fn alloc(&mut self, val: T) -> Handle {
        let idx = self.items.len();
        self.items.push(val);
        Handle(idx)
    }

    pub fn get(&self, h: Handle) -> Option<&T> {
        self.items.get(h.0)
    }

    pub fn get_mut(&mut self, h: Handle) -> Option<&mut T> {
        self.items.get_mut(h.0)
    }
}

/// RAII Buffer Pool: কাজ শেষে buffer স্বয়ংক্রিয়ভাবে clear হয়ে pool-এ ফিরে আসে!
pub struct BufferPool {
    pool: Vec<Vec<u8>>,
    default_cap: usize,
}

impl BufferPool {
    pub fn new(initial: usize, default_cap: usize) -> Self {
        let pool = (0..initial).map(|_| Vec::with_capacity(default_cap)).collect();
        Self { pool, default_cap }
    }

    pub fn checkout(&mut self) -> PooledBuffer<'_> {
        let buf = self.pool.pop().unwrap_or_else(|| Vec::with_capacity(self.default_cap));
        PooledBuffer { buf: Some(buf), owner: self }
    }

    pub fn available(&self) -> usize {
        self.pool.len()
    }
}

pub struct PooledBuffer<'a> {
    buf: Option<Vec<u8>>,
    owner: &'a mut BufferPool,
}

impl Deref for PooledBuffer<'_> {
    type Target = Vec<u8>;
    fn deref(&self) -> &Self::Target {
        self.buf.as_ref().unwrap()
    }
}

impl DerefMut for PooledBuffer<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.buf.as_mut().unwrap()
    }
}

impl Drop for PooledBuffer<'_> {
    fn drop(&mut self) {
        if let Some(mut b) = self.buf.take() {
            b.clear();
            self.owner.pool.push(b);
        }
    }
}

fn main() {
    let mut arena = Arena::with_capacity(16);
    let h1 = arena.alloc("NodeA");
    let h2 = arena.alloc("NodeB");
    println!("Arena items: {:?}, {:?}", arena.get(h1), arena.get(h2));

    let mut pool = BufferPool::new(2, 1024);
    {
        let mut buf = pool.checkout();
        buf.extend_from_slice(b"HTTP/1.1 200 OK");
        println!("Checked out buf len: {}", buf.len());
    } // <-- RAII Drop: cleared ও pool-এ ফেরত গেল!
    println!("Pool available after drop: {}", pool.available());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arena_and_raii_pool() {
        let mut pool = BufferPool::new(1, 64);
        assert_eq!(pool.available(), 1);
        {
            let mut b = pool.checkout();
            b.extend_from_slice(b"abc");
        }
        assert_eq!(pool.available(), 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust-এ Graph/Tree তৈরি করতে `Rc<RefCell<Node>>`-এর চেয়ে `Arena<Node>` + `Handle(usize)`
//    ব্যবহার করলে borrow-checker যুদ্ধ থাকে না, cycle leak হয় না, এবং cache locality ১০ গুণ ভালো হয়!
