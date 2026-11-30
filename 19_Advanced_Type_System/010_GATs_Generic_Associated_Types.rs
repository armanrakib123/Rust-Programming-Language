//! # 010: GATs — Generic Associated Types (`type Item<'a>`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust 1.65-এ GATs (Generic Associated Types) স্থায়ী হওয়ার পর থেকে **Lending Iterator**
//!   (যেমন একটি buffer-কে zero-copy-তে borrow করে পরপর slice দেওয়া) এবং Async Traits সম্ভব হয়েছে!
//!
//! ## Core Concepts:
//! - সাধারণ `Iterator::Item` self-এর lifetime `'a`-এর ওপর নির্ভর করতে পারে না।
//! - GAT `type Item<'a> where Self: 'a;` দিয়ে `next(&'a mut self) -> Option<Self::Item<'a>>` লেখা যায়!

/// Lending Iterator Trait using GAT (`type Item<'a>`)!
pub trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>>;
}

/// Overlapping Windows Iterator: slice-এর ওপর কোনো allocation ছাড়াই `&[T]` window ধার দেয়।
pub struct WindowsMut<'data, T> {
    slice: &'data mut [T],
    size: usize,
    pos: usize,
}

impl<'data, T> WindowsMut<'data, T> {
    pub fn new(slice: &'data mut [T], size: usize) -> Self {
        Self { slice, size, pos: 0 }
    }
}

impl<'data, T> LendingIterator for WindowsMut<'data, T> {
    type Item<'a> = &'a mut [T] where Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>> {
        if self.pos + self.size <= self.slice.len() {
            let start = self.pos;
            self.pos += 1;
            Some(&mut self.slice[start..start + self.size])
        } else {
            None
        }
    }
}

fn main() {
    let mut nums = [1, 2, 3, 4];
    let mut win = WindowsMut::new(&mut nums, 2);
    while let Some(w) = win.next() {
        w[0] *= 10; // Overlapping mutable slices!
        println!("Window mutated: {:?}", w);
    }
    println!("Final array: {:?}", nums);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gat_lending_iterator() {
        let mut data = [1, 1, 1];
        let mut iter = WindowsMut::new(&mut data, 2);
        assert_eq!(iter.next(), Some(&mut [1, 1][..]));
        assert_eq!(iter.next(), Some(&mut [1, 1][..]));
        assert!(iter.next().is_none());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কেন `std::iter::Iterator`-এ mutable overlapping windows (`windows_mut`) দেওয়া যায় না?
//    কারণ `std::iter::Iterator::Item` `&mut self`-এর lifetime-এর সাথে বাঁধা নয় (GAT ছাড়া impossible)!
