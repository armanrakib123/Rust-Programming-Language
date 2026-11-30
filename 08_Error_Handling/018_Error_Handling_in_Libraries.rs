//! # Error Handling in Libraries - পাবলিক ক্রেট/লাইব্রেরি ডিজাইনের সোনালি নিয়ম
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! একটি **Library Crate** ডিজাইন করা এবং একটি **Binary/Application** লেখা সম্পূর্ণ ভিন্ন।
//! লাইব্রেরি ব্যবহারকারীরা (Clients) আপনার এররের ওপর ভিত্তি করে প্রোগ্রামেটিক সিদ্ধান্ত নেবে।
//! তাই লাইব্রেরি এরর অবশ্যই:
//! 1. **Structured & Exhaustive-Friendly** হতে হবে (`#[non_exhaustive]` সহ Enum বা Opaque Struct)।
//! 2. **`Send + Sync + 'static`** হতে হবে যাতে Async (`tokio`) ও মাল্টি-থ্রেডেড কলাররা সহজেই ব্যবহার করতে পারে।
//! 3. **Type Alias** প্রদান করবে (যেমন `std::io::Result<T>` বা `pub type Result<T> = std::result::Result<T, LibError>;`)।
//! 4. **Opaque Error Option**: ইন্টারনাল ডিপেন্ডেন্সির এরর সরাসরি পাবলিক Enum ভ্যারিয়েন্ট হিসেবে
//!    এক্সপোজ না করে এনক্যাপসুলেট করা, যাতে ভবিষ্যতে ইন্টারনাল ক্রেট বদলালেও Breaking Change না হয়!

use std::error::Error;
use std::fmt;

/// লাইব্রেরির নিজস্ব `Result` টাইপ অ্যালিয়াস (যেমন `std::io::Result<T>`)।
pub type Result<T> = std::result::Result<T, CacheError>;

/// ক্যাটাগরি প্রকাশ করে কিন্তু ইন্টারনাল ইমপ্লিমেন্টেশন লুকিয়ে রাখে।
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CacheErrorKind {
    KeyTooLong,
    CapacityExceeded,
    SerializationFailed,
    BackendDisconnected,
}

/// লাইব্রেরির পাবলিক এরর Struct (Opaque Struct Pattern, ঠিক `std::io::Error`-এর মতো)।
/// এর ফিল্ডগুলো প্রাইভেট, তাই ভবিষ্যতে ভেতরের স্ট্রাকচার বদলালেও SemVer Breaking Change হবে না!
#[derive(Debug)]
pub struct CacheError {
    kind: CacheErrorKind,
    message: String,
    source: Option<Box<dyn Error + Send + Sync + 'static>>,
}

impl CacheError {
    pub fn kind(&self) -> CacheErrorKind {
        self.kind
    }

    pub fn is_transient(&self) -> bool {
        matches!(self.kind, CacheErrorKind::BackendDisconnected)
    }

    // প্রাইভেট বা ক্রেট-ইন্টারনাল কনস্ট্রাক্টর
    fn new(kind: CacheErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            source: None,
        }
    }

    fn with_source(
        kind: CacheErrorKind,
        message: impl Into<String>,
        source: impl Error + Send + Sync + 'static,
    ) -> Self {
        Self {
            kind,
            message: message.into(),
            source: Some(Box::new(source)),
        }
    }
}

impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{:?}] {}", self.kind, self.message)
    }
}

impl Error for CacheError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_deref().map(|e| e as &(dyn Error + 'static))
    }
}

/// একটি কাল্পনিক ইন-মেমরি ক্যাশ লাইব্রেরি API
pub struct MiniCache {
    max_items: usize,
    items: std::collections::HashMap<String, Vec<u8>>,
}

impl MiniCache {
    pub fn new(max_items: usize) -> Self {
        Self {
            max_items,
            items: std::collections::HashMap::new(),
        }
    }

    pub fn put(&mut self, key: &str, value: Vec<u8>) -> Result<()> {
        if key.len() > 64 {
            return Err(CacheError::new(
                CacheErrorKind::KeyTooLong,
                format!("কী-এর দৈর্ঘ্য {} বাইট, সর্বোচ্চ সীমা ৬৪", key.len()),
            ));
        }
        if !self.items.contains_key(key) && self.items.len() >= self.max_items {
            return Err(CacheError::new(
                CacheErrorKind::CapacityExceeded,
                format!("ক্যাশ পূর্ণ (সর্বোচ্চ {} আইটেম)", self.max_items),
            ));
        }
        self.items.insert(key.to_string(), value);
        Ok(())
    }

    pub fn parse_and_put(&mut self, key: &str, num_str: &str) -> Result<()> {
        let val: u64 = num_str.parse().map_err(|e| {
            CacheError::with_source(
                CacheErrorKind::SerializationFailed,
                format!("কী '{}'-এর মান পার্স করা যায়নি", key),
                e,
            )
        })?;
        self.put(key, val.to_le_bytes().to_vec())
    }
}

fn main() {
    println!("=== Library Error Design (Opaque Struct + Kind) ডেমো ===");

    // কম্পাইল-টাইমে নিশ্চিত করা যে CacheError অবশ্যই Send + Sync + 'static
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<CacheError>();

    let mut cache = MiniCache::new(1);
    println!("আইটেম ১ যোগ: {:?}", cache.parse_and_put("user:1", "100"));

    // ক্যাপাসিটি অতিক্রম পরীক্ষা
    if let Err(err) = cache.put("user:2", vec![1, 2, 3]) {
        println!("লাইব্রেরি এরর: {} | Transient? {}", err, err.is_transient());
        if err.kind() == CacheErrorKind::CapacityExceeded {
            println!("কলার সিদ্ধান্ত: পুরোনো কী Evict করে আবার চেষ্টা করা যাবে।");
        }
    }

    // সোর্সসহ পার্স এরর পরীক্ষা
    if let Err(err) = cache.parse_and_put("user:1", "not_u64") {
        println!("সিরিয়ালাইজেশন এরর: {} | Source: {:?}", err, err.source());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_library_error_is_send_sync() {
        fn check<T: Send + Sync + Error + 'static>() {}
        check::<CacheError>();
    }

    #[test]
    fn test_cache_errors() {
        let mut cache = MiniCache::new(1);
        assert!(cache.put(&"a".repeat(65), vec![]).is_err());
        assert!(cache.put("k1", vec![1]).is_ok());

        let cap_err = cache.put("k2", vec![2]).unwrap_err();
        assert_eq!(cap_err.kind(), CacheErrorKind::CapacityExceeded);

        let parse_err = cache.parse_and_put("k1", "bad").unwrap_err();
        assert_eq!(parse_err.kind(), CacheErrorKind::SerializationFailed);
        assert!(parse_err.source().is_some());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. লাইব্রেরি পাবলিক করার সময় নিজের টেস্ট স্যুটে অবশ্যই `fn assert_send_sync<T: Send + Sync + 'static>() {}`
//    রাখুন; নতুবা আপনার এরর ভুল করে `Rc` বা non-Send টাইপ ধারণ করলে Async ইউজাররা কম্পাইল এরর পাবে!
// ২. লাইব্রেরি API থেকে থার্ড-পার্টি ডিপেন্ডেন্সির এরর টাইপ (যেমন `reqwest::Error`) সরাসরি পাবলিক
//    ভ্যারিয়েন্ট হিসেবে এক্সপোজ করবেন না, কারণ ডিপেন্ডেন্সির ভার্সন আপগ্রেড করলে আপনার লাইব্রেরিরও
//    Major Breaking Change হয়ে যাবে! একে **SemVer Hazard** বলে।
