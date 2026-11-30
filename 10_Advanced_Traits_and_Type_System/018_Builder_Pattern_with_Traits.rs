//! # Typestate Builder Pattern with Traits (কম্পাইল-টাইম ভ্যালিডেটেড বিল্ডার)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - সাধারণ Builder pattern-এ required field (যেমন HTTP Request-এর `url`) মিস করলে runtime-এ
//!   `Result::Err` বা panic হয়।
//! - Rust-এর Type System, PhantomData এবং Traits ব্যবহার করে আমরা **Typestate Builder** তৈরি
//!   করতে পারি, যাতে required fields না দেওয়া পর্যন্ত `.build()` method-টিই compile না হয়!
//!
//! Core Concepts:
//! - Zero-Sized Type (ZST) marker structs: `NoUrl`, `HasUrl`, `NoMethod`, `HasMethod`।
//! - `PhantomData<T>` compiler-কে type parameter ট্র্যাক করতে সাহায্য করে কোনো runtime memory
//!   খরচ ছাড়াই (`size_of::<PhantomData<T>>() == 0`)।
//! - `.build()` কেবল `RequestBuilder<HasUrl, HasMethod>` এর জন্যই implement করা হয়।
//!
//! Time & Space Complexity:
//! - Compile-time state machine checking: `O(0)` runtime validation cost!

use std::marker::PhantomData;

// Typestate Marker Types (ZST - 0 bytes in memory)
pub struct NoUrl;
pub struct HasUrl;
pub struct NoMethod;
pub struct HasMethod;

#[derive(Debug, PartialEq, Eq)]
pub struct HttpRequest {
    pub url: String,
    pub method: String,
    pub timeout_ms: u64,
}

/// Generic Builder struct যার type parameters বর্তমান state ধারণ করে।
pub struct RequestBuilder<U, M> {
    url: Option<String>,
    method: Option<String>,
    timeout_ms: u64,
    _state: PhantomData<(U, M)>,
}

impl RequestBuilder<NoUrl, NoMethod> {
    pub fn new() -> Self {
        Self {
            url: None,
            method: None,
            timeout_ms: 3000,
            _state: PhantomData,
        }
    }
}

impl Default for RequestBuilder<NoUrl, NoMethod> {
    fn default() -> Self {
        Self::new()
    }
}

/// যেকোনো state থেকে optional `timeout_ms` সেট করা যাবে
impl<U, M> RequestBuilder<U, M> {
    pub fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }
}

/// `url` সেট করলে state `NoUrl` থেকে `HasUrl`-এ transition হয়
impl<M> RequestBuilder<NoUrl, M> {
    pub fn url(self, url: impl Into<String>) -> RequestBuilder<HasUrl, M> {
        RequestBuilder {
            url: Some(url.into()),
            method: self.method,
            timeout_ms: self.timeout_ms,
            _state: PhantomData,
        }
    }
}

/// `method` সেট করলে state `NoMethod` থেকে `HasMethod`-এ transition হয়
impl<U> RequestBuilder<U, NoMethod> {
    pub fn method(self, method: impl Into<String>) -> RequestBuilder<U, HasMethod> {
        RequestBuilder {
            url: self.url,
            method: Some(method.into()),
            timeout_ms: self.timeout_ms,
            _state: PhantomData,
        }
    }
}

/// শুধুমাত্র যখন `HasUrl` ও `HasMethod` উভয়ই পূর্ণ, তখনই `.build()` কল করা যাবে!
impl RequestBuilder<HasUrl, HasMethod> {
    pub fn build(self) -> HttpRequest {
        HttpRequest {
            url: self.url.expect("typestate guarantees url is Some"),
            method: self.method.expect("typestate guarantees method is Some"),
            timeout_ms: self.timeout_ms,
        }
    }
}

fn main() {
    // যেকোনো order-এ url ও method দেওয়া যায়, কিন্তু দুটোই না দিলে compile হবে না!
    let req = RequestBuilder::new()
        .method("POST")
        .timeout_ms(1500)
        .url("https://api.example.com/v1/orders")
        .build();

    println!("Built valid request: {:?}", req);

    // নিচের কোডটি compile error দেবে কারণ `.url(...)` মিসিং:
    // let invalid = RequestBuilder::new().method("GET").build();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn test_typestate_builder_order_independent() {
        let req1 = RequestBuilder::new()
            .url("https://a.com")
            .method("GET")
            .build();
        let req2 = RequestBuilder::new()
            .method("GET")
            .url("https://a.com")
            .build();
        assert_eq!(req1, req2);
        assert_eq!(req1.timeout_ms, 3000);
    }

    #[test]
    fn test_phantom_data_zero_size() {
        assert_eq!(size_of::<PhantomData<(HasUrl, HasMethod)>>(), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Typestate Trade-off: Compile-time safety অসাধারণ, কিন্তু অনেক বেশি required field (যেমন ১০টি)
//    থাকলে Type signature জটিল হয়ে যায় (`typed-builder` crate এটি macro দিয়ে সহজ করে)।
// 2. Consuming (`self`) vs Mutable (`&mut self`) Builder: Typestate পরিবর্তনের জন্য অবশ্যই
//    `self` (ownership move) নিতে হয়, কারণ `&mut self` দিয়ে struct-এর type parameter বদলানো যায় না।
