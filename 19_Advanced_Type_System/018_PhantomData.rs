//! # 018: `PhantomData<T>` (ফ্যান্টম ডেটা — Zero-Sized Type Marker)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - যখন একটি struct-এ generic parameter `<T>` বা lifetime `'a` থাকে, কিন্তু struct-এর কোনো
//!   runtime field-এ তা সরাসরি ব্যবহৃত হয় না (যেমন Typestate, Unit-tagged IDs, বা Raw Pointer
//!   wrapper), তখন compiler "unused type parameter" error দেয়!
//! - **`PhantomData<T>`** হলো একটি 0-byte marker যা compiler-কে ownership, drop check, এবং
//!   variance জানিয়ে দেয়!

use std::marker::PhantomData;

/// টাইপ-ট্যাগড ID: `Id<User>` ও `Id<Order>` দুটোই runtime-এ শুধু `u64` (8 bytes), কিন্তু আলাদা টাইপ!
#[derive(Debug, PartialEq, Eq)]
pub struct TypedId<Entity> {
    raw: u64,
    _marker: PhantomData<Entity>,
}

impl<Entity> TypedId<Entity> {
    pub fn new(raw: u64) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }
    pub fn value(&self) -> u64 {
        self.raw
    }
}

pub struct User;
pub struct Invoice;

fn main() {
    let uid: TypedId<User> = TypedId::new(10);
    let iid: TypedId<Invoice> = TypedId::new(10);
    println!("size_of TypedId<User>: {}", std::mem::size_of::<TypedId<User>>());
    println!("User ID: {}, Invoice ID: {}", uid.value(), iid.value());
    // নিচেরটি compile error: mismatched types `TypedId<User>` vs `TypedId<Invoice>`
    // let _ = uid == iid;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phantom_data_zero_cost() {
        assert_eq!(std::mem::size_of::<TypedId<User>>(), std::mem::size_of::<u64>());
        let id: TypedId<User> = TypedId::new(77);
        assert_eq!(id.value(), 77);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `PhantomData<fn() -> T>` vs `PhantomData<T>`:
//    - `PhantomData<T>` রাখলে আপনার struct শুধু তখনই `Send`/`Sync` হবে যখন `T: Send/Sync` (অর্থাৎ owns `T`)।
//    - কেবল type-tag চাইলে `PhantomData<fn() -> T>` ব্যবহার করলে `T` `!Send` হলেও struct `Send` থাকে!
