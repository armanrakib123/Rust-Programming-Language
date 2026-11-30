//! # 012: Function-Like Procedural Macros (`sql!(...)`, `regex!(...)`)
//!
//! ## Cargo.toml Setup:
//! ```toml
//! [lib]
//! proc-macro = true
//! [dependencies]
//! quote = "1.0"
//! ```
//!
//! ## Core Concepts:
//! - Function-like proc macro (`#[proc_macro]`) দেখতে `macro_rules!`-এর মতো (`my_macro!(...)`),
//!   কিন্তু এর ভেতরে সম্পূর্ণ Rust কোড দিয়ে compile-time validation করা যায়!
//! - উদাহরণ: `sqlx::query!("SELECT id FROM users")` compile-time-এ আসল PostgreSQL-এ connect করে
//!   SQL syntax এবং column type যাচাই করে!
//!
//! ```ignore
//! #[proc_macro]
//! pub fn checked_env(input: TokenStream) -> TokenStream {
//!     let key = input.to_string().trim_matches('"').to_string();
//!     // compile-time logic...
//!     TokenStream::from(quote! { #key })
//! }
//! ```

/// Compile-time SQL/Route validator-এর conceptual simulation
pub fn validate_sql_shape(sql: &str) -> Result<(), &'static str> {
    let upper = sql.trim().to_uppercase();
    if !upper.starts_with("SELECT ") && !upper.starts_with("INSERT ") {
        return Err("Unsupported SQL statement");
    }
    if upper.contains("SELECT *") {
        return Err("FAANG Lint: Avoid `SELECT *`; specify explicit columns");
    }
    Ok(())
}

fn main() {
    println!("Valid SQL: {:?}", validate_sql_shape("SELECT id, email FROM users"));
    println!("Linted SQL: {:?}", validate_sql_shape("SELECT * FROM users"));
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Compile-time validation (SQL, GraphQL, Regex, HTML templates like Leptos/Yew `view!`)
//    runtime bug-কে compile-time error-এ পরিণত করে।
