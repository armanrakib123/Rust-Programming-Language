//! # 015: Lifetime in Iterators (ইটারেটরে লাইফটাইম ও জিরো-কপি ট্রাভার্সাল)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ `Iterator` হলো zero-cost abstraction-এর সেরা উদাহরণ। কাস্টম ডেটা স্ট্রাকচারের জন্য
//! `iter()` (immutable ref `&'a T`), `iter_mut()` (mutable ref `&'a mut T`), এবং `into_iter()`
//! (owned `T`) তৈরি করতে হলে lifetime কীভাবে কাজ করে তা গভীরভাবে জানা দরকার।
//!
//! ## Core Concepts:
//! - **Immutable Iterator (`Iter<'a, T>`)**: `type Item = &'a T;` — কোনো lifetime issue ছাড়াই
//!   সহজেই লেখা যায় কারণ একাধিক `&'a T` একসাথে থাকতে পারে।
//! - **Mutable Iterator (`IterMut<'a, T>`)**: `type Item = &'a mut T;` — এখানে compiler জানে না যে
//!   `slice[1..]` ও `slice[0]` disjoint; তাই `split_first_mut()` (বা `std::mem::take`) ব্যবহার করতে হয়!
//! - **Return `impl Iterator<Item = ...> + 'a`**: ফাংশন থেকে borrowed iterator ফেরত দিতে `+ 'a` লাগে।

/// একটি কাস্টম রিং বা fixed slice container যা `Iter` ও `IterMut` সমর্থন করে।
struct NumberBag {
    items: Vec<i32>,
}

impl NumberBag {
    fn new(items: Vec<i32>) -> Self {
        Self { items }
    }

    /// ফাংশন থেকে lazy iterator return করা (কোনো `Vec` allocate হয় না!)
    fn positives(&self) -> impl Iterator<Item = &i32> + '_ {
        self.items.iter().filter(|&&x| x > 0)
    }

    fn custom_iter(&self) -> BagIter<'_> {
        BagIter { slice: &self.items }
    }

    fn custom_iter_mut(&mut self) -> BagIterMut<'_> {
        BagIterMut { slice: &mut self.items }
    }
}

struct BagIter<'a> {
    slice: &'a [i32],
}

impl<'a> Iterator for BagIter<'a> {
    type Item = &'a i32;

    fn next(&mut self) -> Option<Self::Item> {
        let (first, rest) = self.slice.split_first()?;
        self.slice = rest;
        Some(first)
    }
}

struct BagIterMut<'a> {
    slice: &'a mut [i32],
}

impl<'a> Iterator for BagIterMut<'a> {
    type Item = &'a mut i32;

    fn next(&mut self) -> Option<Self::Item> {
        // `std::mem::take` ব্যবহার করে `self.slice`-কে সাময়িকভাবে empty slice `&mut []` দিয়ে
        // বদলে নেওয়া হয়, যাতে `'a` lifetime অক্ষুণ্ণ রেখে `split_first_mut()` কল করা যায়!
        let slice = std::mem::take(&mut self.slice);
        let (first, rest) = slice.split_first_mut()?;
        self.slice = rest;
        Some(first)
    }
}

fn main() {
    println!("=== 015: Lifetime in Iterators ===");
    let mut bag = NumberBag::new(vec![-5, 10, -2, 20, 30]);

    let pos: Vec<&i32> = bag.positives().collect();
    println!("Positives (lazy): {:?}", pos);

    for val in bag.custom_iter_mut() {
        *val *= 2;
    }

    let all: Vec<&i32> = bag.custom_iter().collect();
    println!("After custom_iter_mut (*2): {:?}", all);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_positives_iterator() {
        let bag = NumberBag::new(vec![-1, 0, 5, 8]);
        let res: Vec<i32> = bag.positives().copied().collect();
        assert_eq!(res, vec![5, 8]);
    }

    #[test]
    fn test_custom_iter_mut() {
        let mut bag = NumberBag::new(vec![1, 2, 3]);
        for x in bag.custom_iter_mut() {
            *x += 10;
        }
        let collected: Vec<i32> = bag.custom_iter().copied().collect();
        assert_eq!(collected, vec![11, 12, 13]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. FAANG Coding Favorite: "Safe Rust-এ কীভাবে `IterMut` লিখবেন?"
//    উত্তর: `self.slice.split_first_mut()` সরাসরি কল করলে `&mut self`-এর lifetime নিয়ে error দেবে।
//    তাই `std::mem::take(&mut self.slice)` ব্যবহার করে `&'a mut [T]`-এর মালিকানা অস্থায়ীভাবে
//    extract করে তারপর `split_first_mut()` ও rest পুনঃস্থাপন করতে হয়—কোনো `unsafe` ছাড়াই!
// 2. `.copied()` (for `Copy` types) ও `.cloned()` ব্যবহার করে `Iterator<Item = &T>`-কে
//    `Iterator<Item = T>`-তে রূপান্তর করা যায়।
