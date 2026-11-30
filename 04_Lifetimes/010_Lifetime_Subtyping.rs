//! # 010: Lifetime Subtyping & Variance (লাইফটাইম সাবটাইপিং ও ভ্যারিয়েন্স)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ যদিও class inheritance নেই, কিন্তু **Subtyping** ঠিকই আছে—এবং তা হয় Lifetimes-এর ওপর!
//! Senior/Staff Rust interview-এ (যেমন Google, Cloudflare, AWS) **Covariance, Invariance,
//! Contravariance** এবং `'static` কীভাবে `'a`-এর subtype হয় তা নিয়ে প্রশ্ন আসে।
//!
//! ## Core Concepts:
//! - যদি `'long: 'short` (`'long` অন্তত `'short` পর্যন্ত বাঁচে), তবে `'long` হলো `'short`-এর **subtype**।
//!   (অর্থাৎ যেখানে short-lived reference দরকার, সেখানে long-lived reference পাস করা যায়!)
//! - **Covariant (`&'a T`)**: `'long` থেকে `'short`-এ shrink করা যায়।
//! - **Invariant (`&'a mut T`)**: mutable reference-এর ভেতরের `T` (এবং যদি `T`-তে lifetime থাকে, যেমন
//!   `&'b mut &'a str`) `'a`-এর ওপর **invariant**—কারণ shrink করতে দিলে dangling pointer হতে পারে!
//! - **Contravariant (`fn(&'a T)`)**: function pointer argument lifetime উল্টো দিকে কাজ করে।

/// একটি Parser যা immutable reference রাখে -> `&'a str` এখানে covariant।
struct Context<'a>(&'a str);

struct Parser<'c, 's: 'c> {
    context: &'c Context<'s>,
}

impl<'c, 's: 'c> Parser<'c, 's> {
    fn parse(&self) -> Result<(), &'s str> {
        Err(&self.context.0[1..])
    }
}

/// যেহেতু `Parser`-এ `context: &'c Context<'s>` এবং `'s: 'c`,
/// তাই `parse_context` ফাংশনে `'s` (বড় lifetime) return করা নিরাপদ—even after `Parser` drops!
fn parse_context(context: Context<'_>) -> Result<(), &str> {
    Parser { context: &context }.parse()
}

/// Covariance demonstration: `&'static str` -> `&'a str`-এ নিরাপদে shrink হয়।
fn accept_any_str<'a>(s: &'a str) -> usize {
    s.len()
}

/// Invariance উদাহরণ: `&mut &'a str`-এ দুটি আলাদা lifetime থাকা নিরাপদ নয় যদি তা একই `'a` হয়।
/// এখানে `assign_short` দেখায় কীভাবে `&'a mut T` invariant হওয়ায় compiler dangling reference আটকায়।
fn replace_ref<'a>(target: &mut &'a str, new_val: &'a str) {
    *target = new_val;
}

fn main() {
    println!("=== 010: Lifetime Subtyping & Variance ===");

    // 1. Subtyping (`'static` is a subtype of any `'a`)
    let static_msg: &'static str = "Static Subsystem";
    println!("Covariant length: {}", accept_any_str(static_msg));

    // 2. Context & Parser with `'s: 'c`
    let ctx = Context("Error:Timeout");
    let err = parse_context(ctx);
    println!("Parsed result: {:?}", err);

    // 3. Invariance safe usage (একই বা দীর্ঘতর lifetime দিয়ে প্রতিস্থাপন)
    let mut current: &str = "initial";
    let longer = String::from("updated_long_string");
    replace_ref(&mut current, &longer);
    println!("Updated mutable ref: {}", current);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subtyping_static_to_short() {
        let s: &'static str = "Google";
        assert_eq!(accept_any_str(s), 6);
    }

    #[test]
    fn test_parser_subtyping() {
        let ctx = Context("XInvalid");
        assert_eq!(parse_context(ctx), Err("Invalid"));
    }

    #[test]
    fn test_replace_ref() {
        let mut slot = "old";
        replace_ref(&mut slot, "new");
        assert_eq!(slot, "new");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কেন `&'a mut T`, `T`-এর ওপর Invariant?
//    ধরুন `slot: &mut &'static str` আছে। যদি এটাকে `&mut &'short str`-এ shrink (covariant) করতে দেওয়া হতো,
//    তবে কেউ `slot`-এ একটি অস্থায়ী `'short` string রেখে দিতে পারত। পরে বাইরে থেকে `slot` পড়লে
//    সেটি `&'static str` হিসেবে dangling pointer হয়ে যেত! তাই Rust `&mut T`-কে `T`-তে invariant রেখেছে।
// 2. Variance Cheat Sheet:
//    - `&'a T` -> `'a` ও `T` উভয়েই Covariant
//    - `&'a mut T` -> `'a`-তে Covariant, কিন্তু `T`-তে Invariant!
//    - `Cell<T>`, `UnsafeCell<T>` -> `T`-তে Invariant
//    - `fn(T) -> U` -> `T`-তে Contravariant, `U`-তে Covariant।
