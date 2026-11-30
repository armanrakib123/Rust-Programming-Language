//! # 011: Existential Types (`impl Trait` in Return Position — RPIT & APIT)
//!
//! ## Core Concepts:
//! - `-> impl Iterator<Item = i32>` মানে: "ফাংশনটি এমন একটি concrete টাইপ রিটার্ন করে যা `Iterator`
//!   implement করে, কিন্তু caller সেই আসল টাইপের নাম জানবে না (Existential Type / Opaque Type)!"
//! - এতে caller-কে complex closure/combinator টাইপ লিখতে হয় না এবং Zero-cost Static Dispatch থাকে।

/// Complex nested iterator টাইপ লুকিয়ে পরিষ্কার `impl Iterator` রিটার্ন করে!
pub fn even_squares(limit: i32) -> impl Iterator<Item = i32> {
    (1..=limit).filter(|x| x % 2 == 0).map(|x| x * x)
}

/// Argument Position `impl Trait` (APIT): ছোট generic syntax sugar
pub fn print_all(items: impl IntoIterator<Item = i32>) {
    for x in items {
        print!("{} ", x);
    }
    println!();
}

fn main() {
    let sq: Vec<i32> = even_squares(6).collect();
    println!("Even squares up to 6: {:?}", sq);
    print_all(even_squares(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rpit_iterator() {
        let out: Vec<i32> = even_squares(6).collect();
        assert_eq!(out, vec![4, 16, 36]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. RPIT (`-> impl Trait`)-এর ভেতর `if cond { vec.into_iter() } else { array.into_iter() }`
//    রিটার্ন করা যায় না, কারণ compile-time-এ একটিই নির্দিষ্ট opaque concrete type থাকতে হবে!
