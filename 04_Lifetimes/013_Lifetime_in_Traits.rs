//! # 013: Lifetime in Traits (ট্রেইট ও ট্রেইট ইমপ্লিমেন্টেশনে লাইফটাইম)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Real-world Rust লাইব্রেরিতে (যেমন `serde::Deserialize<'de>`, `Iterator`, `From<&'a T>`)
//! Trait definition-এ বা `impl Trait for Type`-এ lifetime ব্যবহার করা হয়।
//! এখানে দুটি প্যাটার্ন আছে: Trait-এর নিজস্ব lifetime (`trait Parser<'a>`) বনাম method-এর নিজস্ব
//! lifetime (`fn parse<'a>(...)`) অথবা GAT (Generic Associated Types)।
//!
//! ## Core Concepts:
//! - `trait Decoder<'a>`: পুরো trait-টি `'a`-এর ওপর parameterized (যেমন `serde::Deserialize<'de>`)।
//! - `impl<'a> Trait for Struct<'a>`: Struct-এর lifetime trait-এ পাস করা।
//! - Generic Associated Types (GAT): `type Item<'a> where Self: 'a;` (Rust 1.65+)-এর মাধ্যমে
//!   Lending Iterator-এর মতো অ্যাডভান্সড প্যাটার্ন তৈরি করা যায়।

/// Trait নিজেই একটি lifetime parameter `'a` নিচ্ছে।
trait Tokenizer<'a> {
    fn next_token(&mut self) -> Option<&'a str>;
}

struct SpaceTokenizer<'a> {
    remaining: &'a str,
}

impl<'a> SpaceTokenizer<'a> {
    fn new(input: &'a str) -> Self {
        Self { remaining: input }
    }
}

impl<'a> Tokenizer<'a> for SpaceTokenizer<'a> {
    fn next_token(&mut self) -> Option<&'a str> {
        let trimmed = self.remaining.trim_start();
        if trimmed.is_empty() {
            self.remaining = "";
            return None;
        }
        match trimmed.find(' ') {
            Some(idx) => {
                let token = &trimmed[..idx];
                self.remaining = &trimmed[idx + 1..];
                Some(token)
            }
            None => {
                self.remaining = "";
                Some(trimmed)
            }
        }
    }
}

/// একটি generic function যা `Tokenizer<'a>` trait bound ব্যবহার করে।
fn collect_all<'a, T: Tokenizer<'a>>(tokenizer: &mut T) -> Vec<&'a str> {
    let mut out = Vec::new();
    while let Some(tok) = tokenizer.next_token() {
        out.push(tok);
    }
    out
}

/// Generic Associated Type (GAT) উদাহরণ: এমন trait যার output-এর lifetime কেবল `self`-এর borrow-এর ওপর নির্ভর করে।
trait LendingView {
    type Borrowed<'a>
    where
        Self: 'a;

    fn view<'a>(&'a self) -> Self::Borrowed<'a>;
}

struct WindowBuffer {
    data: Vec<i32>,
}

impl LendingView for WindowBuffer {
    type Borrowed<'a> = &'a [i32] where Self: 'a;

    fn view<'a>(&'a self) -> Self::Borrowed<'a> {
        &self.data
    }
}

fn main() {
    println!("=== 013: Lifetime in Traits ===");
    let text = String::from("rust google systems");
    let mut tok = SpaceTokenizer::new(&text);
    let tokens = collect_all(&mut tok);
    println!("Tokens: {:?}", tokens);

    let wb = WindowBuffer { data: vec![10, 20, 30] };
    println!("GAT LendingView: {:?}", wb.view());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenizer_trait() {
        let line = "  alpha   beta gamma ";
        let mut tok = SpaceTokenizer::new(line);
        assert_eq!(collect_all(&mut tok), vec!["alpha", "beta", "gamma"]);
    }

    #[test]
    fn test_gat_lending_view() {
        let wb = WindowBuffer { data: vec![1, 2] };
        assert_eq!(wb.view(), &[1, 2]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `trait Foo<'a>` vs `trait Foo { fn bar<'a>(&self, ...); }`:
//    - যদি implementor-কে `'a` lifetime-এর ভেতর ডেটা store করতে হয় (যেমন zero-copy deserializer),
//      তবে `trait Foo<'a>` ব্যবহার করুন।
//    - যদি প্রতিবার method কলের সময় আলাদা অস্থায়ী lifetime দরকার হয়, তবে method-এ `<'a>` দিন বা HRTB ব্যবহার করুন।
// 2. GAT (`type Item<'a> where Self: 'a`) Rust 1.65-এ stable হয়েছে; এটি Lending Iterator ও Async Trait-এ
//    ব্যাপকভাবে ব্যবহৃত হয়।
