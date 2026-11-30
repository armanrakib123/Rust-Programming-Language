//! # 008: Multiple & Conditional `impl` Blocks (ইমপ্লিমেন্টেশন ব্লক ও কন্ডিশনাল মেথড)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! একটি struct-এর জন্য একাধিক `impl` ব্লক লেখা কেবল কোড গুছিয়ে রাখার জন্য নয়—এটি Rust-এর
//! **Conditional Trait Implementation** (যেমন: কেবল `T: Ord` হলেই `sort()` মেথড থাকবে, অথবা
//! কেবল `T: Display` হলেই `print()` থাকবে) বাস্তবায়নের মূল হাতিয়ার!
//!
//! ## Core Concepts:
//! - একটি struct-এ যত খুশি আলাদা `impl` ব্লক থাকতে পারে (constructors, getters, trait impls আলাদা করা যায়)।
//! - **Specialized / Conditional `impl`**: `impl<T: PartialOrd + Debug> Pair<T>` — অর্থাৎ `Pair<T>` সব
//!   টাইপের জন্য তৈরি করা যাবে, কিন্তু কিছু মেথড কেবল নির্দিষ্ট trait bound পূরণকারী `T`-এর জন্যই দৃশ্যমান হবে!
//! - **Inherent `impl` vs Trait `impl`**: Inherent methods-এর অগ্রাধিকার trait methods-এর চেয়ে বেশি।

use std::fmt::Display;

#[derive(Debug, PartialEq)]
struct Pair<T> {
    first: T,
    second: T,
}

/// ব্লক ১: যেকোনো `T`-এর জন্য প্রযোজ্য সাধারণ মেথড
impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }

    fn into_tuple(self) -> (T, T) {
        (self.first, self.second)
    }
}

/// ব্লক ২: কেবল তখনই এই মেথডটি available হবে যখন `T` `Display + PartialOrd` উভয়ই ইমপ্লিমেন্ট করে!
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) -> String {
        if self.first >= self.second {
            format!("Largest member is first: {}", self.first)
        } else {
            format!("Largest member is second: {}", self.second)
        }
    }
}

/// ব্লক ৩: কেবল Concrete type (`Pair<f64>`)-এর জন্য বিশেষায়িত `impl` ব্লক!
/// অন্য কোনো `Pair<i32>` বা `Pair<String>`-এ `distance_from_origin()` কল করাই যাবে না।
impl Pair<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.first.powi(2) + self.second.powi(2)).sqrt()
    }
}

fn main() {
    println!("=== 008: Implementation Blocks ===");

    let int_pair = Pair::new(10, 42);
    println!("{}", int_pair.cmp_display());

    let point = Pair::new(3.0_f64, 4.0_f64);
    println!("Distance from origin: {}", point.distance_from_origin());
    println!("Point cmp: {}", point.cmp_display());

    // এমন একটি type যেখানে `Display` বা `PartialOrd` নেই (যেমন `struct NoCmp;`)
    struct NoCmp;
    let raw_pair = Pair::new(NoCmp, NoCmp);
    let (_a, _b) = raw_pair.into_tuple(); // `into_tuple` তবুও কাজ করে!
    println!("Raw pair destructured successfully.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conditional_impl() {
        let p = Pair::new(100, 25);
        assert_eq!(p.cmp_display(), "Largest member is first: 100");
    }

    #[test]
    fn test_concrete_f64_impl() {
        let p = Pair::new(3.0, 4.0);
        assert!((p.distance_from_origin() - 5.0).abs() < 1e-9);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Standard Library-তে এর চমৎকার উদাহরণ: `Vec<T>` যেকোনো `T` রাখতে পারে, কিন্তু `vec.dedup()`
//    কেবল `T: PartialEq` হলেই available, এবং `vec.sort()` কেবল `T: Ord` হলেই available!
// 2. Blanket Implementation (`impl<T: Display> ToString for T`): Conditional `impl` ব্যবহার করে
//    যেকোনো type-এ স্বয়ংক্রিয়ভাবে একটি trait যোগ করা যায়।
// 3. Common Pitfall: দুটি আলাদা concrete `impl` ব্লকে (যেমন `impl Pair<f64>` ও `impl Pair<i32>`)
//    একই নামে মেথড থাকলে সমস্যা নেই, কিন্তু generic `impl<T>` ও concrete `impl Pair<f64>`-এ একই
//    নামে inherent method দিলে compiler ambiguous error দেবে!
