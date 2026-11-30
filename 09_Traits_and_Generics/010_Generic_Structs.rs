//! # Generic Structs - পুনঃব্যবহারযোগ্য ডেটা স্ট্রাকচার ও PhantomData
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! `Vec<T>`, `HashMap<K, V>`, `Box<T>`, `Mutex<T>`—Rust-এর প্রতিটি মূল ডেটা স্ট্রাকচারই
//! Generic Struct। এ ছাড়াও সিস্টেম প্রোগ্রামিংয়ে **PhantomData<T>** ব্যবহার করে কোনো রানটাইম
//! মেমরি খরচ ছাড়াই **Unit/Currency Safety** বা **State Machine (Typestate Pattern)** তৈরি করা হয়।
//!
//! ## Core Concepts:
//! 1. **Type Parameters on Structs**: এক বা একাধিক টাইপ প্যারামিটার `struct Matrix<T, const R: usize, const C: usize>`।
//! 2. **PhantomData<T>**: যখন একটি স্ট্রাক্ট জেনেরিক টাইপ `T` ব্যবহার করে কেবল কম্পাইল-টাইম
//!    চেকিংয়ের জন্য (কোনো ফিল্ডে `T` সংরক্ষণ না করে), তখন কম্পাইলারের "unused type parameter"
//!    এরর এড়াতে `std::marker::PhantomData` ব্যবহার করা হয় (Size = 0 bytes!)।

use std::marker::PhantomData;
use std::mem::size_of;

/// ১. সাধারণ একাধিক টাইপ-প্যারামিটারসহ জেনেরিক স্ট্রাক্ট (যেমন Cache Entry)
#[derive(Debug, Clone, PartialEq)]
struct CacheEntry<K, V> {
    key: K,
    value: V,
    ttl_seconds: u64,
}

impl<K, V> CacheEntry<K, V> {
    fn new(key: K, value: V, ttl_seconds: u64) -> Self {
        Self {
            key,
            value,
            ttl_seconds,
        }
    }
}

/// ২. PhantomData দিয়ে Zero-Cost Typestate / Unit Safety!
/// মার্কার টাইপগুলো (এগুলোর কোনো ফিল্ড নেই, সাইজ 0 bytes)
struct USD;
struct BDT;

/// `Money<Currency>` কম্পাইল-টাইমে নিশ্চিত করে যে ভুল করে USD এবং BDT যোগ হয়ে যাবে না!
/// `PhantomData<C>`-এর সাইজ ০ বাইট, তাই `Money<USD>` ঠিক `u64`-এর সমান মেমরি নেয়।
#[derive(Debug, PartialEq, Eq)]
struct Money<Currency> {
    cents_or_poisha: u64,
    _currency: PhantomData<Currency>,
}

impl<C> Money<C> {
    fn new(amount: u64) -> Self {
        Self {
            cents_or_poisha: amount,
            _currency: PhantomData,
        }
    }

    /// কেবল একই কারেন্সি `C`-এর দুইটি `Money<C>` যোগ করা যাবে—ভিন্ন কারেন্সি হলে কম্পাইল এরর!
    fn add(self, other: Money<C>) -> Money<C> {
        Money::new(self.cents_or_poisha + other.cents_or_poisha)
    }

    fn amount(&self) -> u64 {
        self.cents_or_poisha
    }
}

/// ৩. Const Generics সহ Stack-allocated Fixed Ring/Matrix Buffer
#[derive(Debug)]
struct FixedBuffer<T, const CAP: usize> {
    data: [Option<T>; CAP],
    len: usize,
}

impl<T: Copy, const CAP: usize> FixedBuffer<T, CAP> {
    fn new() -> Self {
        Self {
            data: [None; CAP],
            len: 0,
        }
    }

    fn push(&mut self, val: T) -> Result<(), &'static str> {
        if self.len >= CAP {
            return Err("বাফার পূর্ণ");
        }
        self.data[self.len] = Some(val);
        self.len += 1;
        Ok(())
    }

    fn as_slice(&self) -> &[Option<T>] {
        &self.data[..self.len]
    }
}

fn main() {
    println!("=== Generic Structs & PhantomData ডেমো ===");

    // ১. Zero-sized PhantomData যাচাই
    println!("size_of::<u64>() = {} bytes", size_of::<u64>());
    println!("size_of::<Money<USD>>() = {} bytes", size_of::<Money<USD>>());

    let usd1: Money<USD> = Money::new(500);
    let usd2: Money<USD> = Money::new(250);
    let total_usd = usd1.add(usd2);
    println!("মোট USD (cents): {}", total_usd.amount());

    // নিচের কোড কম্পাইলই হবে না (Compile-time Currency Safety):
    // let bdt: Money<BDT> = Money::new(1000);
    // let invalid = total_usd.add(bdt); // Type mismatch!

    let _bdt: Money<BDT> = Money::new(1000);

    // ২. CacheEntry
    let entry = CacheEntry::new("user:42", vec![1, 2, 3], 300);
    println!("CacheEntry: {:?}", entry);

    // ৩. Const Generic FixedBuffer
    let mut buf: FixedBuffer<i32, 3> = FixedBuffer::new();
    buf.push(10).unwrap();
    buf.push(20).unwrap();
    println!("FixedBuffer: {:?}", buf.as_slice());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phantom_money_zero_overhead() {
        assert_eq!(size_of::<Money<USD>>(), size_of::<u64>());
        let a: Money<BDT> = Money::new(100);
        let b: Money<BDT> = Money::new(50);
        assert_eq!(a.add(b).amount(), 150);
    }

    #[test]
    fn test_fixed_buffer() {
        let mut buf: FixedBuffer<u8, 2> = FixedBuffer::new();
        assert!(buf.push(1).is_ok());
        assert!(buf.push(2).is_ok());
        assert!(buf.push(3).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. NASA-র Mars Climate Orbiter স্যাটেলাইট ধ্বংস হয়েছিল Imperial vs Metric unit মিশে যাওয়ায়!
//    Rust-এ `PhantomData<Unit>` ব্যবহার করে **Zero Runtime Cost**-এ এই ধরনের বাগ কম্পাইল টাইমেই
//    আটকানো যায়—সিস্টেম ডিজাইন ইন্টারভিউতে এটি চমৎকার উদাহরণ।
// ২. স্ট্রাক্ট ডেফিনিশনে সাধারণত Trait Bounds (`struct Foo<T: Ord>`) দেওয়া অনুচিত (যদি না `Drop`
//    ইমপ্লিমেন্টেশনে লাগে); বরং কেবল `impl<T: Ord> Foo<T>` ব্লকে বাউন্ড দিন যাতে স্ট্রাক্টটি ফ্লেক্সিবল থাকে।
