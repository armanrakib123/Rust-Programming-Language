//! # 005: Macro Repetition (`$()*`, `$()+`, `$()?` এবং Separator)
//!
//! ## Core Concepts:
//! - `$( ... )*`: ০ বা ততোধিক বার repeat হবে।
//! - `$( ... )+`: ১ বা ততোধিক বার repeat হবে (খালি ইনপুট আটকাতে দারুণ)।
//! - `$( ... )?`: ০ বা ১ বার (optional trailing comma বা optional argument)।

macro_rules! sum_all {
    ( $( $x:expr ),+ $(,)? ) => {{
        let mut total = 0i64;
        $(
            total += $x as i64;
        )+
        total
    }};
}

/// Nested Repetition: একাধিক Struct + Fields একসাথে তৈরি করা
macro_rules! define_records {
    ( $( $name:ident { $( $field:ident : $ftype:ty ),* $(,)? } );* $(;)? ) => {
        $(
            #[derive(Debug, PartialEq)]
            pub struct $name {
                $( pub $field: $ftype ),*
            }
        )*
    };
}

define_records! {
    Point { x: i32, y: i32 };
    Dimension { width: u32, height: u32 };
}

fn main() {
    println!("Sum: {}", sum_all!(10, 20, 30, 40));
    let p = Point { x: 1, y: 2 };
    let d = Dimension { width: 100, height: 200 };
    println!("{:?} | {:?}", p, d);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repetition_macros() {
        assert_eq!(sum_all!(1, 2, 3, 4, 5,), 15);
        let p = Point { x: 5, y: 6 };
        assert_eq!(p.x + p.y, 11);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Repetition-এ `$x` এবং `$y` দুটি ভিন্ন variable থাকলে তাদের repetition count সমান হতে হবে,
//    নাহলে compiler "meta-variable `x` repeats 3 times, but `y` repeats 2 times" error দেবে।
