//! # Returning Closures from Functions (ফাংশন থেকে ক্লোজার রিটার্ন করা)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Middleware factories, predicate builders, এবং curry/partial-application প্যাটার্নে
//!   একটি ফাংশন থেকে নতুন একটি ক্লোজার রিটার্ন করতে হয়।
//! - কিন্তু প্রতিটি ক্লোজারের type অজানা (unnameable)! তাই সরাসরি `-> |x| ...` লেখা যায় না।
//!   এর দুটি সমাধান আছে: **`impl Fn(...)`** (Static) এবং **`Box<dyn Fn(...)>`** (Dynamic)।
//!
//! Core Concepts:
//! 1. `-> impl Fn(i32) -> i32`:
//!    - Zero-cost, কোনো heap allocation নেই।
//!    - সীমাবদ্ধতা: ফাংশনের সব branch থেকে **একই** concrete closure type রিটার্ন করতে হবে!
//! 2. `-> Box<dyn Fn(i32) -> i32>`:
//!    - `if/else` বা `match` দিয়ে সম্পূর্ণ ভিন্ন ভিন্ন ক্লোজার রিটার্ন করা যায়।
//!    - Heap allocation (Box) ও dynamic dispatch হয়।
//! 3. `move` keyword অপরিহার্য, যাতে local parameter ক্লোজারের ভেতর টিকে থাকে।
//!
//! Time & Space Complexity:
//! - `impl Fn`: `O(0)` heap overhead।
//! - `Box<dyn Fn>`: `1` heap allocation + vtable indirection।

/// ১. Static Dispatch Return (`impl Fn`): একটি নির্দিষ্ট সূত্রের ক্লোজার রিটার্ন করে
pub fn make_linear_scaler(multiplier: i32, offset: i32) -> impl Fn(i32) -> i32 {
    // `multiplier` ও `offset` (`Copy` হলেও `move` দেওয়াই নিয়ম যাতে borrow dangling না হয়)
    move |x| x * multiplier + offset
}

/// ২. Dynamic Dispatch Return (`Box<dyn Fn>`): Runtime condition-এর উপর ভিত্তি করে
/// সম্পূর্ণ ভিন্ন ভিন্ন ক্লোজার রিটার্ন করে!
pub enum PricingMode {
    FlatDiscount(i32),
    PercentageDiscount(i32),
}

pub fn build_pricing_calculator(mode: PricingMode) -> Box<dyn Fn(i32) -> i32> {
    match mode {
        PricingMode::FlatDiscount(amount) => {
            // এই ক্লোজারের type আলাদা
            Box::new(move |price| (price - amount).max(0))
        }
        PricingMode::PercentageDiscount(pct) => {
            // এই ক্লোজারের type সম্পূর্ণ ভিন্ন! তাই `impl Fn` দিয়ে এটা সম্ভব ছিল না
            Box::new(move |price| price - (price * pct / 100))
        }
    }
}

fn main() {
    let scaler = make_linear_scaler(2, 10);
    println!("Linear scaler(5) = {}", scaler(5));

    let flat_calc = build_pricing_calculator(PricingMode::FlatDiscount(25));
    let pct_calc = build_pricing_calculator(PricingMode::PercentageDiscount(20));
    println!("Price 100 with flat discount: {}", flat_calc(100));
    println!("Price 100 with 20% discount: {}", pct_calc(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_impl_fn_return() {
        let f = make_linear_scaler(3, -1);
        assert_eq!(f(10), 29);
        assert_eq!(f(0), -1);
    }

    #[test]
    fn test_boxed_dyn_fn_branches() {
        let flat = build_pricing_calculator(PricingMode::FlatDiscount(50));
        assert_eq!(flat(30), 0); // Floor at 0
        assert_eq!(flat(120), 70);

        let pct = build_pricing_calculator(PricingMode::PercentageDiscount(10));
        assert_eq!(pct(200), 180);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Lifetime Elision with `impl Fn`: যদি রিটার্ন করা ক্লোজারটি একটি input reference `&'a str`
//    borrow করে, তবে signature-এ `+ 'a` বা `+ use<'a>` লিখতে হয়, নতুবা Rust ধরে নেয়
//    ক্লোজারটি `'static` বা lifetime mismatch হয়।
// 2. `Box<dyn Fn(...) + Send + Sync>`: Multithreaded web framework-এ (যেমন Axum/Actix)
//    handler রিটার্ন বা store করতে `+ Send + Sync` যোগ করতে হয়।
