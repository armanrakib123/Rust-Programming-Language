//! # 001: Macro Fundamentals (ম্যাক্রো ফান্ডামেন্টালস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ ম্যাক্রো হলো **Compile-time Code Generation (Metaprogramming)**।
//! - `println!`, `vec!`, `#[derive(Debug, Serialize)]`, `tokio::select!` — সবই ম্যাক্রো!
//! - ফাংশন যেখানে fixed সংখ্যক ও নির্দিষ্ট টাইপের আর্গুমেন্ট নেয়, ম্যাক্রো সেখানে variable
//!   সংখ্যক আর্গুমেন্ট, ভিন্ন টাইপ এবং AST-লেভেলে কোড তৈরি করতে পারে।

/// সহজ Declarative Macro উদাহরণ (`!`-চিহ্ন দিয়ে কল করা হয়)
macro_rules! say_hello {
    () => {
        "Hello from compile-time macro!"
    };
    ($name:expr) => {
        format!("Hello, {}!", $name)
    };
}

fn main() {
    println!("{}", say_hello!());
    println!("{}", say_hello!("FAANG Rust Engineer"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_macro_basics() {
        assert_eq!(say_hello!(), "Hello from compile-time macro!");
        assert_eq!(say_hello!("Google"), "Hello, Google!");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Function vs Macro: সাধারণ কাজ ফাংশন/জেনেরিক দিয়ে করা গেলে কখনো ম্যাক্রো লিখবেন না;
//    ম্যাক্রো compile time বাড়ায় এবং error message কঠিন করে।
