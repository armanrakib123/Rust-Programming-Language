//! # 020: Advanced Type System Mini Project — Compile-Time Unit-Safe & Typestate HTTP Request Builder
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! `Newtype`, `PhantomData`, `Typestate`, `GAT`/Generic Bounds, এবং Zero-Sized Types মিলিয়ে
//! একটি compile-time safe **HTTP Request Pipeline** তৈরি করা যেখানে URL ও Auth ছাড়া request
//! পাঠানো compile-time-এ অসম্ভব!

use std::marker::PhantomData;

pub struct MissingUrl;
pub struct HasUrl;
pub struct Unauthenticated;
pub struct Authenticated;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Milliseconds(pub u64);

pub struct HttpRequestBuilder<UrlState, AuthState> {
    url: Option<String>,
    token: Option<String>,
    timeout: Milliseconds,
    _markers: PhantomData<(UrlState, AuthState)>,
}

impl HttpRequestBuilder<MissingUrl, Unauthenticated> {
    pub fn new() -> Self {
        Self {
            url: None,
            token: None,
            timeout: Milliseconds(5000),
            _markers: PhantomData,
        }
    }
}

impl<AuthState> HttpRequestBuilder<MissingUrl, AuthState> {
    pub fn url(self, url: impl Into<String>) -> HttpRequestBuilder<HasUrl, AuthState> {
        HttpRequestBuilder {
            url: Some(url.into()),
            token: self.token,
            timeout: self.timeout,
            _markers: PhantomData,
        }
    }
}

impl<UrlState> HttpRequestBuilder<UrlState, Unauthenticated> {
    pub fn bearer_auth(self, token: impl Into<String>) -> HttpRequestBuilder<UrlState, Authenticated> {
        HttpRequestBuilder {
            url: self.url,
            token: Some(token.into()),
            timeout: self.timeout,
            _markers: PhantomData,
        }
    }
}

impl<UrlState, AuthState> HttpRequestBuilder<UrlState, AuthState> {
    pub fn timeout(mut self, timeout: Milliseconds) -> Self {
        self.timeout = timeout;
        self
    }
}

/// কেবল যখন `HasUrl` এবং `Authenticated` উভয়েই পূর্ণ হবে তখনই `send()` কল করা যাবে!
impl HttpRequestBuilder<HasUrl, Authenticated> {
    pub fn send(self) -> String {
        format!(
            "GET {} [Auth: {}..., Timeout: {}ms]",
            self.url.unwrap(),
            &self.token.unwrap()[..4],
            self.timeout.0
        )
    }
}

fn main() {
    let response = HttpRequestBuilder::new()
        .url("https://api.faang.dev/v1/profile")
        .timeout(Milliseconds(1500))
        .bearer_auth("tok_live_98765")
        .send();

    println!("Sent: {}", response);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_time_safe_http_builder() {
        let out = HttpRequestBuilder::new()
            .bearer_auth("abcd1234")
            .url("https://example.com")
            .send();
        assert!(out.contains("https://example.com"));
        assert!(out.contains("Auth: abcd..."));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. এখানে `.url(...)` আর `.bearer_auth(...)` যেকোনো ক্রমে কল করা যায় (2 independent type params),
//    কিন্তু দুটিই সেট না করা পর্যন্ত `.send()` মেথডটি অস্তিত্বই রাখে না!
