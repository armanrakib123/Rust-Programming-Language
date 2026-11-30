//! # 011: Attribute Macros (`#[log_duration]`, `#[tokio::main]`)
//!
//! ## Cargo.toml Setup:
//! ```toml
//! [lib]
//! proc-macro = true
//! [dependencies]
//! syn = { version = "2.0", features = ["full"] }
//! quote = "1.0"
//! ```
//!
//! ## Attribute Macro কীভাবে কাজ করে:
//! - Derive macro কেবল struct/enum-এ বসে ও মূল item বদলাতে পারে না।
//! - কিন্তু **Attribute Macro** (`#[proc_macro_attribute]`) ফাংশন বা struct-কে **সম্পূর্ণ wrap বা
//!   replace** করতে পারে! (যেমন `#[tokio::main]` একটি `async fn main()`-কে `fn main() { Runtime::new()... }`-এ রূপান্তর করে)।
//!
//! ```ignore
//! #[proc_macro_attribute]
//! pub fn log_duration(_attr: TokenStream, item: TokenStream) -> TokenStream {
//!     let func = parse_macro_input!(item as syn::ItemFn);
//!     let vis = &func.vis;
//!     let sig = &func.sig;
//!     let block = &func.block;
//!     TokenStream::from(quote! {
//!         #vis #sig {
//!             let __start = std::time::Instant::now();
//!             let __res = (|| #block)();
//!             println!("Took {:?}", __start.elapsed());
//!             __res
//!         }
//!     })
//! }
//! ```

use std::time::Instant;

/// Attribute macro যে wrapper behaviour দেয় তার runtime equivalent:
pub fn with_timing<F: FnOnce() -> R, R>(label: &str, f: F) -> R {
    let start = Instant::now();
    let res = f();
    println!("[{}] took {:?}", label, start.elapsed());
    res
}

fn main() {
    let sum = with_timing("compute", || (1..=1000).sum::<u64>());
    println!("Sum = {}", sum);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `#[tracing::instrument]` ও `#[tokio::main]` হলো Rust ecosystem-এর সবচেয়ে বেশি ব্যবহৃত attribute macros।
