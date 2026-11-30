//! # 013: TokenStream Processing (`proc_macro` vs `proc_macro2`)
//!
//! ## Cargo.toml Setup:
//! ```toml
//! [dependencies]
//! proc-macro2 = "1.0"
//! quote = "1.0"
//! ```
//!
//! ## কেন `proc_macro2` ব্যবহার করা হয়:
//! - `proc_macro::TokenStream` কেবল `proc-macro = true` crate-এর ভেতরেই কাজ করে, ফলে সরাসরি
//!   `cargo test`-এ unit test করা যায় না!
//! - **`proc_macro2::TokenStream`** সাধারণ library ও unit test-এ কাজ করে! তাই সবসময় business
//!   logic `proc_macro2`-তে লিখে শেষে `.into()` দিয়ে `proc_macro::TokenStream` রিটার্ন করবেন।

/// `proc_macro2` স্টাইলে টোকেন ট্রি প্রসেসিংয়ের সহজ ডিমো
#[derive(Debug, PartialEq)]
pub enum MiniToken {
    Ident(String),
    Punct(char),
    Literal(String),
}

pub fn tokenize_simple(src: &str) -> Vec<MiniToken> {
    let mut tokens = Vec::new();
    for part in src.split_whitespace() {
        if part.chars().all(|c| c.is_ascii_digit()) {
            tokens.push(MiniToken::Literal(part.to_string()));
        } else if part.len() == 1 && !part.chars().next().unwrap().is_alphanumeric() {
            tokens.push(MiniToken::Punct(part.chars().next().unwrap()));
        } else {
            tokens.push(MiniToken::Ident(part.to_string()));
        }
    }
    tokens
}

fn main() {
    let toks = tokenize_simple("let x = 42 ;");
    println!("Tokenized stream: {:?}", toks);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize() {
        assert_eq!(
            tokenize_simple("x + 1"),
            vec![
                MiniToken::Ident("x".into()),
                MiniToken::Punct('+'),
                MiniToken::Literal("1".into())
            ]
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Proc-macro crate testability rule: `expand_impl(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream`
//    আলাদা ফাংশনে রাখলে আপনি `cargo test` দিয়ে সহজেই unit test চালাতে পারবেন!
