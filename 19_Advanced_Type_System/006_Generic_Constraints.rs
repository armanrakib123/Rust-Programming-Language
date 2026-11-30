//! # 006: Generic Constraints (জটিল `where` bounds ও Implied Bounds)
//!
//! ## Core Concepts:
//! - Struct definition-এ অপ্রয়োজনীয় trait bound না দিয়ে কেবল `impl` ব্লকে দেওয়া ভালো, যাতে
//!   `MyStruct<T>` তৈরি করা সহজ হয় (যেমন `Vec<T>`-এর definition-এ `T: Clone` নেই, কেবল `clone()` impl-এ আছে)।
//! - `T: ?Sized` (Unsized bound): `str` বা `[T]`-এর মতো dynamically sized types গ্রহণ করতে।

use std::fmt::Debug;

/// Struct definition-এ কোনো অপ্রয়োজনীয় bound নেই!
pub struct Wrapper<T: ?Sized> {
    pub inner: T,
}

/// কেবল যখন `T: Debug` তখনই `print_debug` মেথড পাওয়া যাবে।
impl<T: Debug + ?Sized> Wrapper<T> {
    pub fn describe(&self) -> String {
        format!("Wrapped({:?})", &self.inner)
    }
}

/// Complex where clause with associated type constraint
pub fn collect_debug_items<I>(iter: I) -> Vec<String>
where
    I: IntoIterator,
    I::Item: Debug,
{
    iter.into_iter().map(|item| format!("{:?}", item)).collect()
}

fn main() {
    let w = Wrapper { inner: 42 };
    println!("{}", w.describe());
    println!("Items: {:?}", collect_debug_items([10, 20, 30]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generic_constraints() {
        assert_eq!(collect_debug_items(["a", "b"]), vec!["\"a\"", "\"b\""]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust API Guideline: Struct-এ trait bound না দিয়ে শুধু `impl` বা মেথডে দিন (যদি না `Drop`
//    ব্লকের জন্য struct-এ bound জরুরি হয়)।
