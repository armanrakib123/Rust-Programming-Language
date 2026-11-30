//! # 009: Lifetime Bounds (`T: 'a` এবং `'b: 'a`)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! যখন কোনো generic type `T`-কে আপনি এমন একটি struct-এ রাখছেন বা এমন একটি reference-এর ভেতর
//! সংরক্ষণ করছেন যার lifetime `'a`, তখন compiler-কে নিশ্চিত করতে হয় যে `T`-এর ভেতরে থাকা কোনো
//! reference `'a`-এর আগে expire হয়ে যাবে না! ঠিক এই কাজের জন্যই **`T: 'a`** bound ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! - **`T: 'a`** (Type outlives lifetime): `T`-এর ভেতরের সমস্ত reference অন্তত `'a` পর্যন্ত valid।
//!   (যদি `T` owned type যেমন `i32` বা `String` হয়, তবে এটি স্বয়ংক্রিয়ভাবে `T: 'a` পূরণ করে)।
//! - **`'b: 'a`** (Lifetime outlives lifetime): `'b` scope-টি `'a` scope-কে সম্পূর্ণ cover করে।
//! - Modern Rust (2018+) অনেক ক্ষেত্রে `struct Ref<'a, T>(&'a T)`-তে `T: 'a` স্বয়ংক্রিয়ভাবে infer করে।

use std::fmt::Debug;

/// একটি generic reference wrapper। আধুনিক Rust-এ `T: 'a` স্বয়ংক্রিয়ভাবে inferred হয়,
/// তবে স্পষ্টতার জন্য (এবং trait bound-এ) `where T: 'a` লেখা যায়।
#[derive(Debug)]
struct RefHolder<'a, T: 'a> {
    value: &'a T,
}

impl<'a, T: 'a + Debug> RefHolder<'a, T> {
    fn print(&self) {
        println!("Held value: {:?}", self.value);
    }
}

/// `'b: 'a` bound ব্যবহার করে একটি `&'b T`-কে `&'a T`-তে রূপান্তর (shrink) করা হচ্ছে।
fn coerce_lifetime<'a, 'b, T>(input: &'b T) -> &'a T
where
    'b: 'a,
    T: 'b,
{
    input
}

/// Trait Object (`Box<dyn Debug + 'a>`)-এ lifetime bound অত্যন্ত গুরুত্বপূর্ণ!
/// Default ভাবে `Box<dyn Trait>` আসলে `Box<dyn Trait + 'static>` বোঝায়।
/// যদি Trait Object-এর ভেতর `'a` reference-যুক্ত struct রাখতে চান, তবে `+ 'a` লিখতেই হবে।
fn make_printable<'a, T>(item: T) -> Box<dyn Debug + 'a>
where
    T: Debug + 'a,
{
    Box::new(item)
}

fn main() {
    println!("=== 009: Lifetime Bounds ===");
    let x = 100;
    let holder = RefHolder { value: &x };
    holder.print();

    let long_lived = String::from("Long-lived data");
    {
        let coerced: &String = coerce_lifetime(&long_lived);
        println!("Coerced in inner scope: {}", coerced);
    }

    let local_text = String::from("Local reference target");
    let borrowed_holder = RefHolder { value: &local_text };
    // `borrowed_holder` `'static` নয়, কিন্তু `+ 'a` bound-এর কারণে `Box<dyn Debug + 'a>`-তে রাখা গেল!
    let boxed_debug: Box<dyn Debug + '_> = make_printable(borrowed_holder);
    println!("Trait object with lifetime bound: {:?}", boxed_debug);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ref_holder_with_owned() {
        let val = 42;
        let h = RefHolder { value: &val };
        assert_eq!(*h.value, 42);
    }

    #[test]
    fn test_coerce_lifetime() {
        let s = String::from("hello");
        let r = coerce_lifetime(&s);
        assert_eq!(r, "hello");
    }

    #[test]
    fn test_trait_object_non_static() {
        let local = String::from("non-static");
        let holder = RefHolder { value: &local };
        let obj = make_printable(holder);
        let formatted = format!("{:?}", obj);
        assert!(formatted.contains("non-static"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Interview Gold: `Box<dyn MyTrait>`-এর default lifetime bound কী?
//    উত্তর: `'static` (`Box<dyn MyTrait + 'static>`)! অন্যদিকে `&'a dyn MyTrait`-এর default bound `'a`।
//    তাই non-`'static` struct-কে `Box<dyn MyTrait>`-এ রাখতে গেলে `Box<dyn MyTrait + 'a>` লিখতে হয়।
// 2. `T: 'static` আর `&'static T`-এর মতোই, `T: 'a` মানে `T`-এর নিজের lifetime `'a` নয়—বরং
//    `T`-এর ভেতরের কোনো reference `'a`-এর চেয়ে ছোট নয়।
