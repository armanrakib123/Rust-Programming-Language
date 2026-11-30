//! # `thiserror` Library - প্রোডাকশন লাইব্রেরির জন্য বয়লারপ্লেট-মুক্ত এরর ডিজাইন
//!
//! ## Cargo.toml `[dependencies]` (এই ফাইলটি চালানোর জন্য প্রয়োজন):
//! ```toml
//! [dependencies]
//! thiserror = "2.0"
//! ```
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! স্ট্যান্ডার্ড Rust (`std`) দিয়ে একটি কাস্টম এরর Enum লিখতে গেলে প্রতিটির জন্য হাতে লিখে
//! `impl Display`, `impl Error` (`source()`), এবং `impl From<...>` লিখতে হয়—যা প্রচুর
//! বয়লারপ্লেট তৈরি করে। **`thiserror`** একটি Procedural Macro (`#[derive(Error)]`) যা কম্পাইল
//! টাইমে ঠিক সেই একই `std::error::Error`, `Display`, এবং `From` কোড জেনারেট করে!
//!
//! ## `std` vs `thiserror` তুলনা:
//! - **Runtime Overhead**: শূন্য (0)! `thiserror` কোনো নতুন র্যাপার টাইপ তৈরি করে না; এটি কেবল
//!   আপনার নিজস্ব `enum`/`struct`-এর জন্য `std` ট্রেইটগুলো অটো-জেনারেট করে।
//! - **কখন ব্যবহার করবেন**: লাইব্রেরি, SDK, বা যেসব ডোমেইন মডিউলে কলারকে এরর ভ্যারিয়েন্ট `match`
//!   করতে হবে (Structured Error Types)। (অন্যদিকে অ্যাপ্লিকেশন লেভেলের জন্য `anyhow` উত্তম)।
//!
//! ## Core Attributes in `thiserror`:
//! - `#[error("...")]`: `Display` ট্রেইট জেনারেট করে (ফিল্ড ইন্টারপোলেশন `{0}`, `{field}` সাপোর্ট করে)।
//! - `#[from]`: স্বয়ংক্রিয়ভাবে `From<T>` ইমপ্লিমেন্ট করে এবং সেটিকে `source()` হিসেবে চিহ্নিত করে।
//! - `#[source]`: `From` ইমপ্লিমেন্ট না করে কেবল `Error::source()`-এ রিটার্ন করার জন্য।
//! - `#[error(transparent)]`: ভেতরের এররের `Display` এবং `source()` সরাসরি ফরওয়ার্ড করে।

use std::io;
use std::num::ParseIntError;
use thiserror::Error;

/// প্রোডাকশন-গ্রেড পেমেন্ট কনফিগারেশন ও গেটওয়ে এরর `thiserror` দিয়ে।
/// হাতে `Display`, `Error`, `From` লেখার ~৬০ লাইন কোড এখানে মাত্র ~১৫ লাইনে হয়ে গেছে!
#[derive(Debug, Error)]
pub enum ConfigError {
    /// `#[from]` স্বয়ংক্রিয়ভাবে `From<io::Error> for ConfigError` এবং `source()` তৈরি করে
    #[error("কনফিগারেশন ফাইল পড়তে ব্যর্থ হয়েছে")]
    Io(#[from] io::Error),

    /// স্ট্রিং পার্সিং এরর: `{field}` ও `{source}` সরাসরি ডিসপ্লে স্ট্রিংয়ে ব্যবহার করা যায়
    #[error("ফিল্ড '{field}'-এর সংখ্যা পার্স করা যায়নি")]
    ParseField {
        field: String,
        #[source] // এখানে From নেই, কারণ একাধিক ফিল্ডের জন্য ParseIntError আসতে পারে
        source: ParseIntError,
    },

    /// ডোমেইন-নির্দিষ্ট ভ্যালিডেশন এরর
    #[error("পোর্ট {port} গ্রহণযোগ্য নয় (১ থেকে ৬৫৫৩৫-এর মধ্যে হতে হবে)")]
    InvalidPort { port: u16 },

    /// বাহ্যিক অজানা এররকে স্বচ্ছভাবে র্যাপ করা (`Display` ও `source` ভেতরের এররে ডেলিগেট হয়)
    #[error(transparent)]
    Unexpected(#[from] Box<dyn std::error::Error + Send + Sync>),
}

/// ফাইল থেকে পোর্ট লোড করার ফাংশন: `?` নির্বিঘ্নে কাজ করে
pub fn load_server_port(path: &str) -> Result<u16, ConfigError> {
    // io::Error -> ConfigError::Io (স্বয়ংক্রিয়ভাবে #[from] দ্বারা)
    let raw = std::fs::read_to_string(path)?;

    // এখানে #[source] ব্যবহার করে ম্যানুয়ালি ফিল্ডের নামসহ র্যাপ করা হলো
    let port: u16 = raw.trim().parse().map_err(|source| ConfigError::ParseField {
        field: String::from("SERVER_PORT"),
        source,
    })?;

    if port == 0 {
        return Err(ConfigError::InvalidPort { port });
    }

    Ok(port)
}

fn main() {
    println!("=== thiserror Library Demo ===");

    match load_server_port("non_existent_config.env") {
        Ok(port) => println!("সার্ভার পোর্ট: {}", port),
        Err(err) => {
            println!("এরর (Display): {}", err);
            // `Error::source()` অটো-জেনারেটেড হওয়ায় মূল io::Error এখানে পাওয়া যাবে
            if let Some(src) = std::error::Error::source(&err) {
                println!("মূল কারণ (Source): {}", src);
            }
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `thiserror` বনাম `anyhow`: ইন্টারভিউতে বলুন—"**Libraries use `thiserror`, Applications use `anyhow`**"।
//    লাইব্রেরি থেকে `anyhow::Error` রিটার্ন করলে কলার `match` করে এরর হ্যান্ডেল করতে পারে না।
// ২. একই টাইপের দুইটি ভ্যারিয়েন্টে `#[from]` দেওয়া যায় না (যেমন দুইটি ভ্যারিয়েন্টেই `#[from] io::Error`
//    থাকলে কম্পাইলার `From<io::Error>` কনফ্লিক্ট দেবে)। এমন ক্ষেত্রে `#[source]` ব্যবহার করুন।
// ৩. `thiserror` কোনো পাবলিক ডিপেন্ডেন্সি লিক করে না—কলারের কাছে আপনার এরর টাইপ সাধারণ `std::error::Error`-ই!
