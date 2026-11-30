//! # 008: Procedural Macro Concepts (প্রসিডিউরাল ম্যাক্রোর ধারণা)
//!
//! ## Cargo.toml Setup (Proc-Macro আলাদা crate হতে হয়!):
//! ```toml
//! [lib]
//! proc-macro = true
//!
//! [dependencies]
//! syn = { version = "2.0", features = ["full"] }
//! quote = "1.0"
//! proc-macro2 = "1.0"
//! ```
//!
//! ## ৩ ধরনের Procedural Macros:
//! 1. **Derive Macros**: `#[derive(MyTrait)]` (যেমন `serde::Serialize`)
//! 2. **Attribute Macros**: `#[route(GET, "/users")]` (যেমন `#[tokio::main]`, `#[axum::debug_handler]`)
//! 3. **Function-like Macros**: `sql!("SELECT * FROM users")` (যেমন `sqlx::query!`)
//!
//! নিচে একটি conceptual TokenStream transformer দেখানো হয়েছে (std Rust দিয়ে simulated):

/// আসল `proc_macro::TokenStream`-এর কাজ compile-time-এ Rust কোডের টোকেন নিয়ে নতুন কোড রিটার্ন করা।
pub fn simulate_proc_macro_transform(struct_name: &str, fields: &[&str]) -> String {
    let field_list = fields.join(", ");
    format!(
        "impl Describe for {} {{\n    fn fields(&self) -> &'static str {{ \"{}\" }}\n}}",
        struct_name, field_list
    )
}

fn main() {
    let generated = simulate_proc_macro_transform("Order", &["id", "amount", "currency"]);
    println!("Generated Rust Code at Compile Time:\n{}", generated);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Proc-macro কেন আলাদা crate-এ থাকতে হয়? কারণ compiler-কে আগে proc-macro crate compile করে
//    নিজের plugin হিসেবে লোড করতে হয়, তারপর আপনার মূল crate compile করতে হয়!
