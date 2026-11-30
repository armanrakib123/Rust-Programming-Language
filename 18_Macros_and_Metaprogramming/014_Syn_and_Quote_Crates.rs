//! # 014: Syn and Quote Crates (`syn` ও `quote` আর্কিটেকচার)
//!
//! ## Cargo.toml:
//! ```toml
//! [dependencies]
//! syn = { version = "2.0", features = ["full"] }
//! quote = "1.0"
//! proc-macro2 = "1.0"
//! ```
//!
//! ## দুটি ক্র্যেটের ভূমিকা:
//! - **`syn`**: কাঁচা `TokenStream`-কে strongly-typed Rust AST (`DeriveInput`, `ItemFn`, `FieldsNamed`)-এ পার্স করে।
//! - **`quote`**: AST বা Rust template থেকে আবার `proc_macro2::TokenStream` তৈরি করে (`quote! { impl #name ... }`)।
//!
//! ```ignore
//! // syn + quote দিয়ে struct-এর সব field নাম extract করার real snippet:
//! let fields = match &ast.data {
//!     syn::Data::Struct(s) => match &s.fields {
//!         syn::Fields::Named(n) => n.named.iter().map(|f| &f.ident).collect::<Vec<_>>(),
//!         _ => panic!("Only named fields supported"),
//!     },
//!     _ => panic!("Only structs supported"),
//! };
//! let expanded = quote! {
//!     impl #name {
//!         pub fn field_names() -> &'static [&'static str] {
//!             &[ #( stringify!(#fields) ),* ]
//!         }
//!     }
//! };
//! ```

pub trait FieldInspect {
    fn field_names() -> &'static [&'static str];
}

pub struct Profile {
    pub username: String,
    pub email: String,
}

impl FieldInspect for Profile {
    fn field_names() -> &'static [&'static str] {
        &["username", "email"]
    }
}

fn main() {
    println!("Profile fields: {:?}", Profile::field_names());
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `syn`-এ `features = ["full"]` কেবল দরকার হলে নেবেন (attribute macro-তে `ItemFn` পার্স করতে);
//    শুধু derive macro হলে default features রাখলে compile time অনেক দ্রুত হয়!
