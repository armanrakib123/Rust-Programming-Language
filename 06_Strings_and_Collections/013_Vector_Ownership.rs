//! # 013: Vector Ownership, Borrowing & Heterogeneity (`Enum` in `Vec`)
//!
//! এই ফাইলে `Vec<T>`-এর ভেতরের element-এর Ownership, Move/Borrow rules এবং `Enum` দিয়ে
//! heterogeneous data সংরক্ষণের কৌশল দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Vector-এ একটি element borrow থাকা অবস্থায় `vec.push()` করলে **reallocation** হতে পারে,
//!   যার ফলে পুরনো reference-টি dangling pointer হয়ে যেত—Rust Borrow Checker এটি compile-time-এই আটকে দেয়!
//! - Polymorphic data রাখার জন্য `Box<dyn Trait>`-এর বদলে `Enum` ব্যবহার করলে Heap indirection কমে।
//!
//! ## Core Concepts:
//! - Iterator/Borrow invalidation অসম্ভব Rust-এ।
//! - `std::mem::take` বা `std::mem::replace` দিয়ে `&mut Vec<T>` থেকে element move-out করা যায়।
//! - `enum` দিয়ে একই `Vec`-এ বিভিন্ন type-এর data রাখা যায়।

#[derive(Debug, PartialEq)]
pub enum SpreadsheetCell {
    Int(i64),
    Float(f64),
    Text(String),
}

/// দুটি আলাদা index-এ mutable access পাওয়া (`split_at_mut`)
pub fn swap_elements<T>(slice: &mut [T], i: usize, j: usize) {
    slice.swap(i, j);
}

/// Condition অনুযায়ী Vec থেকে String extract করা (`mem::take` ব্যবহার করে)
pub fn take_first_text(cells: &mut [SpreadsheetCell]) -> Option<String> {
    for cell in cells.iter_mut() {
        if let SpreadsheetCell::Text(s) = cell {
            // s থেকে owned String সরিয়ে খালি String রেখে দিচ্ছি (কোনো extra clone ছাড়াই!)
            return Some(std::mem::take(s));
        }
    }
    None
}

fn main() {
    // ১. Borrowing Invalidation প্রতিরোধ (Classic Rust Interview Example)
    let mut nums = vec![1, 2, 3, 4];
    let first = &nums[0]; // Immutable borrow শুরু
    // nums.push(5);      // <-- Compile Error! Reallocation হলে `first` dangling হয়ে যাবে।
    println!("First element: {}", first);
    // এখানে `first`-এর শেষ ব্যবহার হয়ে গেছে (NLL - Non-Lexical Lifetimes)
    nums.push(5); // এখন mutable borrow বৈধ!
    println!("After push: {:?}", nums);

    // ২. Split borrow: একই Vec-এর দুটি আলাদা অংশে একসাথে mutable borrow
    let (left, right) = nums.split_at_mut(2);
    left[0] += 100;
    right[0] += 200;
    println!("After split_at_mut: {:?}", nums);

    // ৩. Heterogeneous Vector using Enum
    let mut row = vec![
        SpreadsheetCell::Int(42),
        SpreadsheetCell::Text(String::from("FAANG")),
        SpreadsheetCell::Float(99.95),
    ];
    println!("Row: {:?}", row);

    if let Some(extracted) = take_first_text(&mut row) {
        println!("Extracted text without clone: '{}'", extracted);
    }
    println!("Row after mem::take: {:?}", row);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_take_first_text_moves_without_clone() {
        let mut row = vec![
            SpreadsheetCell::Int(1),
            SpreadsheetCell::Text(String::from("Secret")),
        ];
        assert_eq!(take_first_text(&mut row), Some(String::from("Secret")));
        assert_eq!(row[1], SpreadsheetCell::Text(String::new()));
    }

    #[test]
    fn test_swap_elements() {
        let mut v = vec![10, 20, 30];
        swap_elements(&mut v, 0, 2);
        assert_eq!(v, vec![30, 20, 10]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Question: C++-এ `std::vector` iterate করার সময় `push_back` করলে কী হয়?
//    উত্তর: Iterator invalidation / Undefined Behavior। Rust compile-time-এ Borrow Checker দিয়ে এটি 100% প্রতিরোধ করে।
// 2. একটি `Vec<T>`-এর ভেতর থেকে একটি `T` (non-Copy) সরাসরি `let x = vec[0];` করে move করা যায় না;
//    তার বদলে `vec.remove(0)`, `vec.swap_remove(0)`, অথবা `std::mem::take(&mut vec[0])` ব্যবহার করতে হয়।
// 3. `Vec<MyEnum>` ব্যবহার করুন `Vec<Box<dyn MyTrait>>`-এর চেয়ে যখন variants-এর সংখ্যা সসীম ও জানা থাকে (Cache-friendly)।
