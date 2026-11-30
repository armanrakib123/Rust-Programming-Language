//! # 012: Generic Methods (জেনেরিক মেথড)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - একটি struct-এর type parameter ছাড়াও নির্দিষ্ট মেথডের নিজস্ব independent generic
//!   type parameter থাকতে পারে (যেমন `Container<T>::zip<U>` বা `Parser::parse_as<R>`).
//!
//! ## Core Concepts:
//! - `impl<T> MyStruct<T>` ব্লকের ভেতরে মেথডে `fn convert<U>(self) -> ...` লেখা যায়।
//! - কিছু মেথড কেবল নির্দিষ্ট trait bound-এর জন্য implement করা যায় (Conditional Implementation)।

/// দুটি আলাদা টাইপ ধরে রাখার Generic Pair struct।
#[derive(Debug, PartialEq)]
pub struct Pair<X, Y> {
    pub first: X,
    pub second: Y,
}

// সব ধরনের X, Y-এর জন্য মেথড
impl<X, Y> Pair<X, Y> {
    pub fn new(first: X, second: Y) -> Self {
        Self { first, second }
    }

    /// মেথডের নিজস্ব Generic parameters `<A, B>` — অন্য একটি `Pair<A, B>`-এর সাথে mixup করে।
    pub fn mixup<A, B>(self, other: Pair<A, B>) -> Pair<X, B> {
        Pair {
            first: self.first,
            second: other.second,
        }
    }
}

// Conditional Implementation: কেবল যখন `X` এবং `Y` উভয়েই `PartialOrd + Copy` হবে তখনই `max_if_same`-জাতীয় লজিক চলবে।
impl<T: PartialOrd + Copy> Pair<T, T> {
    pub fn larger(&self) -> T {
        if self.first >= self.second {
            self.first
        } else {
            self.second
        }
    }
}

fn main() {
    let p1 = Pair::new(10, 3.14);
    let p2 = Pair::new("Hello", 'R');
    // p1 থেকে first (i32) এবং p2 থেকে second (char) নিয়ে নতুন Pair<i32, char> তৈরি হলো
    let mixed = p1.mixup(p2);
    println!("Mixed pair: {:?}", mixed);

    let nums = Pair::new(42, 99);
    println!("Larger number: {}", nums.larger());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mixup_generic_method() {
        let a = Pair::new(1, "drop_me");
        let b = Pair::new(999, true);
        assert_eq!(a.mixup(b), Pair::new(1, true));
    }

    #[test]
    fn test_conditional_impl() {
        let p = Pair::new(7, 12);
        assert_eq!(p.larger(), 12);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Blanket Implementation vs Conditional Implementation: Rust-এ আপনি একই মেথড কেবল তখনই
//    উন্মুক্ত করতে পারেন যখন ভেতরের টাইপগুলো নির্দিষ্ট Trait মেনে চলে (যেমন `Vec<T>::sort` কেবল `T: Ord`-এর জন্য)।
// 2. `turbofish` syntax (`obj.method::<TargetType>()`) ব্যবহার করে compiler-কে explicit টাইপ জানানো যায়।
