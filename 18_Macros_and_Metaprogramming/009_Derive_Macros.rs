//! # 009: Derive Macros (`#[derive(...)]` অভ্যন্তরীণ কাজ)
//!
//! ## Cargo.toml for Real Proc-Macro Crate:
//! ```toml
//! [lib]
//! proc-macro = true
//! [dependencies]
//! syn = "2.0"
//! quote = "1.0"
//! ```
//!
//! ## আসল Proc-Macro Crate-এ Derive Macro কোড যেমন হয়:
//! ```ignore
//! use proc_macro::TokenStream;
//! use quote::quote;
//! use syn::{parse_macro_input, DeriveInput};
//!
//! #[proc_macro_derive(HelloMacro)]
//! pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
//!     let ast = parse_macro_input!(input as DeriveInput);
//!     let name = &ast.ident;
//!     let expanded = quote! {
//!         impl HelloMacro for #name {
//!             fn hello_macro() {
//!                 println!("Hello, Macro! My name is {}!", stringify!(#name));
//!             }
//!         }
//!     };
//!     TokenStream::from(expanded)
//! }
//! ```

pub trait HelloMacro {
    fn hello_macro() -> String;
}

pub struct Pancakes;
impl HelloMacro for Pancakes {
    fn hello_macro() -> String {
        format!("Hello, Macro! My name is {}!", stringify!(Pancakes))
    }
}

fn main() {
    println!("{}", Pancakes::hello_macro());
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Derive Macro আসল Struct-কে পরিবর্তন (modify) করে না! এটি কেবল Struct-এর definition
//    পড়ে তার জন্য অতিরিক্ত `impl ...` ব্লক যোগ করে।
