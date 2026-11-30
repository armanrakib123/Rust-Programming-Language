//! # 018: Generic Metaprogramming (Macros + Traits + Generics সমন্বয়)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Standard library-তে `PartialEq`, `Debug`, `Hash` কীভাবে 1-element থেকে 12-element tuple-এর
//!   জন্য implement করা আছে? একটি recursive `macro_rules!` দিয়ে সব tuple size-এর জন্য trait impl
//!   generate করে!

pub trait TupleLen {
    fn tuple_len(&self) -> usize;
}

/// Tuple length অনুযায়ী একসাথে অনেকগুলো generic impl জেনারেট করার ম্যাক্রো!
macro_rules! impl_tuple_len {
    ($count:expr => $( $T:ident ),+ ) => {
        impl< $( $T ),+ > TupleLen for ( $( $T, )+ ) {
            fn tuple_len(&self) -> usize {
                $count
            }
        }
    };
}

impl_tuple_len!(1 => A);
impl_tuple_len!(2 => A, B);
impl_tuple_len!(3 => A, B, C);
impl_tuple_len!(4 => A, B, C, D);

fn main() {
    let t2 = (10, "rust");
    let t4 = (1, 2.0, 'c', true);
    println!("t2 len: {}, t4 len: {}", t2.tuple_len(), t4.tuple_len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tuple_metaprogramming() {
        assert_eq!((1,).tuple_len(), 1);
        assert_eq!((1, 2, 3).tuple_len(), 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Axum (Handler extractors) ও Bevy (ECS Systems) ঠিক এই macro-for-tuples টেকনিক ব্যবহার
//    করে 1 থেকে 16টি generic parameter-এর জন্য trait implement করে!
