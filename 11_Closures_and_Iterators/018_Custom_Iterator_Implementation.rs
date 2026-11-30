//! # Custom Iterator Implementation (কাস্টম ইটারেটর: `DoubleEndedIterator` ও `ExactSizeIterator`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - শুধু `Iterator` নয়, production data structures (যেমন Ring Buffer, Paginated Cursor,
//!   বা Range)-এ `DoubleEndedIterator` (`.rev()` সমর্থনের জন্য) এবং `ExactSizeIterator`
//!   (`.len()` সমর্থনের জন্য) implement করলে caller-রা পুরো stdlib ecosystem-এর সুবিধা পায়।
//!
//! Core Concepts:
//! - `Iterator`: সামনে থেকে `next(&mut self)`।
//! - `DoubleEndedIterator`: পেছন থেকে `next_back(&mut self)`—ফলে `.rev()` কাজ করে!
//! - `ExactSizeIterator`: `len(&self) -> usize` (যখন বাকি item-এর সংখ্যা ঠিক জানা থাকে)।
//! - `FusedIterator`: marker trait যা গ্যারান্টি দেয় একবার `None` হলে আর কখনো `Some` আসবে না।
//!
//! Time & Space Complexity:
//! - RingBuffer-এ `O(1)` per step (front ও back দু'দিক থেকেই), `O(1)` extra memory।

use std::iter::FusedIterator;

/// একটি Fixed-Capacity Circular Ring Buffer (FIFO / Deque-style)।
/// এর উপর আমরা এমন একটি Borrowing Iterator তৈরি করব যা সামনে ও পেছন উভয় দিক থেকে চলবে!
pub struct RingBuffer<T> {
    data: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> RingBuffer<T> {
    pub fn with_capacity(cap: usize) -> Self {
        let mut data = Vec::with_capacity(cap);
        for _ in 0..cap {
            data.push(None);
        }
        Self { data, head: 0, len: 0 }
    }

    pub fn push_back(&mut self, value: T) -> Result<(), T> {
        let cap = self.data.len();
        if cap == 0 || self.len == cap {
            return Err(value);
        }
        let tail = (self.head + self.len) % cap;
        self.data[tail] = Some(value);
        self.len += 1;
        Ok(())
    }

    pub fn iter(&self) -> RingIter<'_, T> {
        RingIter {
            buf: self,
            front_offset: 0,
            back_offset: self.len,
        }
    }
}

/// Custom Borrowing Iterator: `front_offset` এবং `back_offset` দিয়ে দু'দিক থেকে shrink করে।
pub struct RingIter<'a, T> {
    buf: &'a RingBuffer<T>,
    front_offset: usize,
    back_offset: usize, // Exclusive upper bound
}

impl<'a, T> Iterator for RingIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.front_offset >= self.back_offset {
            return None;
        }
        let cap = self.buf.data.len();
        let idx = (self.buf.head + self.front_offset) % cap;
        self.front_offset += 1;
        self.buf.data[idx].as_ref()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.back_offset - self.front_offset;
        (rem, Some(rem))
    }
}

impl<'a, T> DoubleEndedIterator for RingIter<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front_offset >= self.back_offset {
            return None;
        }
        self.back_offset -= 1;
        let cap = self.buf.data.len();
        let idx = (self.buf.head + self.back_offset) % cap;
        self.buf.data[idx].as_ref()
    }
}

impl<'a, T> ExactSizeIterator for RingIter<'a, T> {}
impl<'a, T> FusedIterator for RingIter<'a, T> {}

fn main() {
    let mut ring = RingBuffer::with_capacity(4);
    for val in ["req_1", "req_2", "req_3"] {
        ring.push_back(val).unwrap();
    }

    let it = ring.iter();
    println!("Exact remaining len: {}", it.len());

    let forward: Vec<&&str> = it.collect();
    println!("Forward: {:?}", forward);

    // `DoubleEndedIterator` থাকায় `.rev()` সরাসরি কাজ করছে!
    let reversed: Vec<&&str> = ring.iter().rev().collect();
    println!("Reversed: {:?}", reversed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ring_double_ended_and_exact_size() {
        let mut ring = RingBuffer::with_capacity(3);
        ring.push_back(10).unwrap();
        ring.push_back(20).unwrap();
        ring.push_back(30).unwrap();
        assert_eq!(ring.push_back(40), Err(40)); // Full check

        let mut it = ring.iter();
        assert_eq!(it.len(), 3);
        assert_eq!(it.next(), Some(&10));
        assert_eq!(it.next_back(), Some(&30));
        assert_eq!(it.len(), 1);
        assert_eq!(it.next(), Some(&20));
        assert_eq!(it.next_back(), None);
        assert_eq!(it.next(), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `front` ও `back` Meet-in-the-Middle Invariant: `DoubleEndedIterator`-এ `next()` এবং
//    `next_back()` কখনোই একে অপরকে অতিক্রম করবে না; এক দিক থেকে নেওয়া item অন্য দিক থেকে
//    আর yield হওয়া উচিত নয়!
// 2. Wrap-around Arithmetic: Ring buffer-এ `(head + offset) % cap` ব্যবহার করে
//    circular indexing নিরাপদ রাখা হয়।
