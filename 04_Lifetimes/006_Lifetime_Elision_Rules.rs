//! # 006: Lifetime Elision Rules (লাইফটাইম ইলিশন রুলস)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এর প্রতিটি reference-এর পেছনেই একটি lifetime থাকে, কিন্তু আমরা সবসময় `'a` লিখি না।
//! কারণ compiler-এ তিনটি **Lifetime Elision Rules** বিল্ট-ইন আছে যা predictable ক্ষেত্রে
//! স্বয়ংক্রিয়ভাবে lifetime বসিয়ে দেয়। Interview-এ এই ৩টি নিয়ম হুবহু বলতে পারা খুব জরুরি!
//!
//! ## Core Concepts (Compiler-এর ৩টি Elision Rule):
//! 1. **Rule 1 (Input lifetimes)**: প্রতিটি input reference parameter তার নিজস্ব আলাদা lifetime পায়।
//!    (যেমন: `fn foo(x: &str, y: &str)` -> `fn foo<'a, 'b>(x: &'a str, y: &'b str)`)।
//! 2. **Rule 2 (Single input lifetime)**: যদি ঠিক একটি input lifetime parameter থাকে, তবে সেই
//!    lifetime-টি সমস্ত output lifetime parameter-এ assign করা হয়।
//!    (যেমন: `fn first_word(s: &str) -> &str` -> `fn first_word<'a>(s: &'a str) -> &'a str`)।
//! 3. **Rule 3 (Method with `&self` / `&mut self`)**: যদি একাধিক input lifetime থাকে এবং তাদের একটি
//!    `&self` বা `&mut self` হয়, তবে `self`-এর lifetime সমস্ত output reference-এ assign হয়।
//! - যদি ৩টি নিয়ম প্রয়োগের পরও কোনো output lifetime অনির্ধারিত থাকে, তবে compile error হবে!

/// Rule 1 ও Rule 2-এর উদাহরণ:
/// আমরা লিখেছি: `fn first_word(s: &str) -> &str`
/// Compiler যেভাবে দেখে: `fn first_word<'a>(s: &'a str) -> &'a str`
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    s
}

/// Rule 1 প্রয়োগ হলেও Rule 2 ও 3 এখানে খাটে না, কারণ:
/// ২টি input reference আছে, কোনোটিই `&self` নয়। তাই এখানে elision সম্ভব নয় -> explicit `'a` বাধ্যতামূলক।
fn pick_non_empty<'a>(primary: &'a str, fallback: &'a str) -> &'a str {
    if primary.is_empty() {
        fallback
    } else {
        primary
    }
}

struct TextBuffer {
    content: String,
}

impl TextBuffer {
    fn new(s: &str) -> Self {
        Self {
            content: s.to_string(),
        }
    }

    /// Rule 3-এর উদাহরণ:
    /// দুটি input (`&self` এবং `prefix: &str`), কিন্তু `&self` থাকায় output-এর lifetime
    /// স্বয়ংক্রিয়ভাবে `&self`-এর lifetime হয়ে যায়!
    /// Expanded: `fn after_prefix<'a, 'b>(&'a self, prefix: &'b str) -> &'a str`
    fn after_prefix(&self, prefix: &str) -> &str {
        self.content.strip_prefix(prefix).unwrap_or(&self.content)
    }
}

fn main() {
    println!("=== 006: Lifetime Elision Rules ===");
    let sentence = "Rust compiler infers lifetimes";
    println!("First word (Rule 2): {}", first_word(sentence));
    println!("Pick non-empty: {}", pick_non_empty("", "Default"));

    let buf = TextBuffer::new("bearer_token_12345");
    let suffix;
    {
        let p = String::from("bearer_");
        // Rule 3-এর কারণে `suffix` `buf`-এর lifetime পায়, `p`-এর নয়!
        suffix = buf.after_prefix(&p);
    }
    println!("Suffix after inner prefix dropped (Rule 3): {}", suffix);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_2_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("singleword"), "singleword");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn test_rule_3_method_elision() {
        let buf = TextBuffer::new("key:value");
        let val;
        {
            let k = String::from("key:");
            val = buf.after_prefix(&k);
        }
        assert_eq!(val, "value");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Elision-এর ইতিহাস: Rust 1.0-এর আগে সব জায়গায় `<'a>` লিখতে হতো। Ergonomics বাড়ানোর জন্য
//    এই ৩টি deterministic rule যোগ করা হয়েছে। মনে রাখবেন: এটি magic বা type inference নয়,
//    কেবল syntactic sugar!
// 2. Common Pitfall: Rule 3 কেবল `&self` বা `&mut self`-এর ক্ষেত্রে output-এ `self`-এর lifetime দেয়।
//    যদি আপনি struct-এর ভেতরে থাকা কোনো `'a` lifetime (যেমন `struct Foo<'a>`) ফেরত দিতে চান
//    যা `self` drop হলেও বাঁচবে, তবে explicit ভাবে `fn get(&self) -> &'a str` লিখতে হবে!
