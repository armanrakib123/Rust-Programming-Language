//! # Test Module Organization in Rust
//! 
//! এই মডিউলে একটি ক্রিটেরিয়া অনুযায়ী সাব-মডিউল এবং প্রাইভেট ফাংশন টেস্ট করার জন্য টেস্ট অর্গানাইজেশন স্ট্রাকচার দেখানো হয়েছে।
//!
//! ## Core Concepts:
//! 1. **`#[cfg(test)]`**: কোড কম্পাইল করার সময় শুধুমাত্র `cargo test` কমান্ডের সময় টেস্ট মডিউল ইনক্লুড করে।
//! 2. **`use super::*`**: প্যারেন্ট মডিউলের প্রাইভেট ফাংশন এবং স্ট্রাক্টগুলো টেস্ট মডিউলের ভেতর অ্যাক্সেস করতে সাহায্য করে।
//! 3. কোডবেস স্কেল করার সময় টেস্টগুলোকে ফাইল বা সাব-মডিউলে ভাগ করা।

pub struct Calculator {
    memory: f64,
}

impl Calculator {
    pub fn new() -> Self {
        Self { memory: 0.0 }
    }

    /// প্রাইভেট হেল্পার ফাংশন - যা মডিউলের ভেতর থেকে টেস্ট করা যায়
    fn internal_round(val: f64) -> f64 {
        (val * 100.0).round() / 100.0
    }

    pub fn add(&mut self, a: f64, b: f64) -> f64 {
        self.memory = Self::internal_round(a + b);
        self.memory
    }

    pub fn get_memory(&self) -> f64 {
        self.memory
    }
}

fn main() {
    println!("=== Test Module Organization Demo ===");
    let mut calc = Calculator::new();
    println!("Add 1.234 and 5.678: {}", calc.add(1.234, 5.678));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculator_addition() {
        let mut calc = Calculator::new();
        let res = calc.add(2.5, 3.1);
        assert_eq!(res, 5.6);
    }

    #[test]
    fn test_internal_rounding_logic() {
        // প্রাইভেট ফাংশন সরাসরি সুপার মডিউল থেকে টেস্ট করা যাচ্ছে
        let rounded = Calculator::internal_round(3.14159);
        assert_eq!(rounded, 3.14);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Private Testing**: Rust-এ ইনলাইন `mod tests` মডিউল প্রাইভেট ফাংশনগুলো অ্যাক্সেস করতে পারে, যা ইউনিট টেস্টকে খুব ফ্লেক্সিবল করে তোলে।
// 2. **Separation**: বড় মডিউলগুলোতে টেস্ট কোড আলাদা ফাইলে রেখে `path` এট্রিবিউট ব্যবহার করে কোড ক্লিন রাখা যায়।
