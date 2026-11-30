//! # 019: Macro Design Best Practices (ম্যাক্রো ডিজাইনের সেরা অভ্যাস)
//!
//! ## উৎপাদন ও বড় টিমের নিয়মাবলি:
//! 1. **Thin Macro Wrapper**: ভারী লজিক ম্যাক্রোর ভেতর না লিখে সাধারণ generic/helper ফাংশনে
//!    রাখুন এবং ম্যাক্রো থেকে শুধু সেই ফাংশন কল করুন (compile speed + clear type errors!)।
//! 2. **`$crate::` ব্যবহার**: `#[macro_export]` ম্যাক্রোর ভেতর নিজস্ব crate-এর item রেফার করতে
//!    অবশ্যই `$crate::my_fn` লিখুন, নাহলে অন্য crate-এ ব্যবহার করলে path না পেয়ে ফেল করবে।
//! 3. **Evaluation-Once Guarantee**: `$x:expr`-কে ম্যাক্রোর ভেতরে দুবার বসালে `$x` (যেমন
//!    `fetch_next()`) দুবার execute হয়ে বাগ তৈরি করবে! একবার `let val = $x;` করে bind করুন।

/// Anti-pattern এড়ানো: `$val:expr` একবারই evaluate হবে!
macro_rules! log_and_return {
    ($val:expr) => {{
        let evaluated = $val;
        println!("[EVAL] {} => {:?}", stringify!($val), evaluated);
        evaluated
    }};
}

fn side_effect_counter(c: &mut i32) -> i32 {
    *c += 1;
    *c
}

fn main() {
    let mut n = 0;
    let res = log_and_return!(side_effect_counter(&mut n));
    // নিশ্চিতভাবে একবারই কল হয়েছে (n == 1)!
    println!("Final n: {}, res: {}", n, res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_once() {
        let mut n = 0;
        let out = log_and_return!(side_effect_counter(&mut n));
        assert_eq!(n, 1);
        assert_eq!(out, 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `dbg!(expr)` ঠিক একইভাবে একবারই expression evaluate করে এবং সেটির ownership ফিরিয়ে দেয়!
