//! # 007: Macro Expansion & Debugging (`cargo-expand`, `trace_macros!`)
//!
//! ## CLI Commands (Macro ডিবাগিংয়ের জন্য):
//! ```bash
//! cargo install cargo-expand
//! cargo expand                 # পুরো crate-এর সব ম্যাক্রো expand করে আসল Rust কোড দেখায়!
//! cargo expand module::fn_name # শুধু নির্দিষ্ট ফাংশন দেখায়
//! ```
//!
//! ## Core Concepts:
//! - **TT Muncher Pattern**: জটিল DSL পার্স করার জন্য recursive `macro_rules!` যা একের পর এক
//!   token tree গিলে ফেলে।

/// TT Muncher উদাহরণ: প্রতিটি expression-কে একে একে লগ করে vector-এ জমায়
macro_rules! trace_vec {
    // Base case
    (@acc $vec:ident) => {};
    // Recursive step: মাথা ($head) নিয়ে বাকি ($tail) পুনরায় কল করে
    (@acc $vec:ident $head:expr $(, $tail:expr)*) => {
        $vec.push(($head, stringify!($head)));
        trace_vec!(@acc $vec $($tail),*);
    };
    ( $( $item:expr ),* $(,)? ) => {{
        let mut v = Vec::new();
        trace_vec!(@acc v $($item),*);
        v
    }};
}

fn main() {
    let traced = trace_vec!(1 + 1, 2 * 3, 10 - 4);
    for (val, src) in &traced {
        println!("Source `{}` => Value {}", src, val);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_tt_muncher() {
        let v = trace_vec!(10, 20 + 5);
        assert_eq!(v, vec![(10, "10"), (25, "20 + 5")]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `@acc` internal rule pattern ব্যবহার করলে caller কখনো internal helper arm ভুল করে কল করবে না।
// 2. Recursion limit (default 128) পার হলে `#![recursion_limit = "256"]` দিতে হয়।
