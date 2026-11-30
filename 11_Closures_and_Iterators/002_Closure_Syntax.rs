//! # Closure Syntax & Type Inference (ক্লোজার সিনট্যাক্স ও টাইপ ইনফারেন্স)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - সাধারণ ফাংশনে (`fn`) সব parameter ও return type লিখতে হয়, কিন্তু ক্লোজারে
//!   compiler ব্যবহারের স্থান (usage site) দেখে type স্বয়ংক্রিয়ভাবে infer করে।
//! - তবে ক্লোজারের type প্রথম যে type দিয়ে ব্যবহার হয়, তাতেই "lock" হয়ে যায়—এটি না জানলে
//!   প্রায়ই রহস্যময় compiler error হয়!
//!
//! Core Concepts:
//! - চারটি বৈধ সিনট্যাক্স রূপ:
//!   1. `fn  add_one_v1 (x: u32) -> u32 { x + 1 }`
//!   2. `let add_one_v2 = |x: u32| -> u32 { x + 1 };`
//!   3. `let add_one_v3 = |x| { x + 1 };`
//!   4. `let add_one_v4 = |x| x + 1;` (এক লাইনের expression হলে `{}` বাদ দেওয়া যায়)
//! - Single-type Inference Lock: একবার `identity(5i32)` কল করলে `identity("hi")` আর চলবে না!
//!
//! Time & Space Complexity:
//! - Compile-time type inference (`O(0)` runtime cost)।

/// চারটি ফর্মেই কীভাবে একই লজিক লেখা যায় তার প্রদর্শনী
pub fn syntax_variations(n: i32) -> (i32, i32, i32, i32) {
    fn add_one_fn(x: i32) -> i32 {
        x + 1
    }
    let add_one_full = |x: i32| -> i32 { x + 1 };
    let add_one_inferred_block = |x| { x + 1 };
    let add_one_concise = |x| x + 1;

    (
        add_one_fn(n),
        add_one_full(n),
        add_one_inferred_block(n),
        add_one_concise(n),
    )
}

/// Multi-parameter ও zero-parameter ক্লোজার, সাথে explicit return type কখন লাগে
pub fn multi_param_demo() -> (i32, &'static str) {
    // Zero-parameter closure
    let get_tag = || "PROD-EU";

    // Explicit type annotation দরকার হয় যখন compiler context থেকে infer করতে পারে না
    let weighted_sum = |a: i32, b: i32, weight: i32| -> i32 {
        let sum = a + b;
        sum * weight
    };

    (weighted_sum(3, 7, 2), get_tag())
}

fn main() {
    println!("Syntax variations for 10: {:?}", syntax_variations(10));
    println!("Multi-param demo: {:?}", multi_param_demo());

    // Type Inference Lock উদাহরণ:
    let echo = |x| x;
    let num = echo(42i32); // এখানে `echo` locked হয়ে গেল `i32 -> i32` হিসেবে!
    println!("Echoed i32: {}", num);
    // নিচের লাইনটি আনকমেন্ট করলে Compile Error হবে ("expected `i32`, found `&str`"):
    // let txt = echo("hello");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syntax_variations_equal() {
        assert_eq!(syntax_variations(0), (1, 1, 1, 1));
        assert_eq!(syntax_variations(-5), (-4, -4, -4, -4));
    }

    #[test]
    fn test_multi_param() {
        assert_eq!(multi_param_demo(), (20, "PROD-EU"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Polymorphic Closure নেই: Rust-এ ক্লোজার কখনো generic (`<T>`) হতে পারে না!
//    `let id = |x| x;` প্রথমবার ব্যবহারের সাথে সাথেই একটি নির্দিষ্ট concrete type-এ bound হয়।
// 2. Unused Closure Error: আপনি যদি কোনো ক্লোজার লিখে একবারও কল না করেন এবং parameter-এর
//    type annotate না করেন, তবে compiler `type annotations needed` error দেবে।
