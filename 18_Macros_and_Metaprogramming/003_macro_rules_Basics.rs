//! # 003: `macro_rules!` Basics (নিয়ম ও Match Arms)
//!
//! ## Core Concepts:
//! - একাধিক match arm দেওয়া যায়: ওপর থেকে নিচে প্রথম যেটি মিলে সেটি expand হয়।
//! - Delimiters হিসেবে `()`, `[]`, `{}` যেকোনোটি ব্যবহার করা যায় (`vec![]`, `vec!()` একই)।

macro_rules! calculate {
    (add $a:expr, $b:expr) => {
        $a + $b
    };
    (mul $a:expr, $b:expr) => {
        $a * $b
    };
    (eval $e:expr) => {{
        let val: i64 = $e;
        println!("{} = {}", stringify!($e), val);
        val
    }};
}

fn main() {
    println!("Add: {}", calculate!(add 10, 20));
    println!("Mul: {}", calculate!(mul 6, 7));
    let _ = calculate!(eval 2 + 3 * 4);
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_calculate_arms() {
        assert_eq!(calculate!(add 3, 4), 7);
        assert_eq!(calculate!(mul 3, 4), 12);
        assert_eq!(calculate!(eval 10 - 3), 7);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `stringify!($e)` compile-time-এ কোনো expression-কে string literal-এ রূপান্তর করে (debug
//    লগিং ও `assert!` ম্যাক্রোর মতো)!
