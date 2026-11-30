//! # 010: Custom Derive Macro with Helper Attributes (`#[builder(default)]`)
//!
//! ## Cargo.toml:
//! ```toml
//! [lib]
//! proc-macro = true
//! [dependencies]
//! syn = "2.0"
//! quote = "1.0"
//! ```
//!
//! ## আসল Proc-Macro Implement করার প্যাটার্ন:
//! ```ignore
//! #[proc_macro_derive(Builder, attributes(builder))]
//! pub fn derive_builder(input: TokenStream) -> TokenStream {
//!     let input = parse_macro_input!(input as DeriveInput);
//!     let name = input.ident;
//!     let builder_name = quote::format_ident!("{}Builder", name);
//!     // struct fields iterate করে Option<T> fields ও setter methods generate করা হয়
//!     TokenStream::from(quote! {
//!         pub struct #builder_name { /* ... */ }
//!     })
//! }
//! ```

/// `#[derive(Builder)]` compile-time-এ যে কোড generate করে তার পূর্ণাঙ্গ উদাহরণ:
#[derive(Debug, PartialEq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Default)]
pub struct ServerConfigBuilder {
    host: Option<String>,
    port: Option<u16>,
}

impl ServerConfigBuilder {
    pub fn host(mut self, h: impl Into<String>) -> Self {
        self.host = Some(h.into());
        self
    }
    pub fn port(mut self, p: u16) -> Self {
        self.port = Some(p);
        self
    }
    pub fn build(self) -> Result<ServerConfig, &'static str> {
        Ok(ServerConfig {
            host: self.host.ok_or("Missing field: host")?,
            port: self.port.unwrap_or(8080),
        })
    }
}

fn main() {
    let cfg = ServerConfigBuilder::default()
        .host("0.0.0.0")
        .port(3000)
        .build()
        .unwrap();
    println!("Built config: {:?}", cfg);
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `syn::Error::new_spanned(&field, "error msg").to_compile_error()` ব্যবহার করলে
//    compile error ঠিক ভুল field-এর নিচে লাল দাগ (span) দেখায়!
