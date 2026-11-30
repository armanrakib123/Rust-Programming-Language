//! # `anyhow` Library - অ্যাপ্লিকেশন, CLI ও সার্ভিস হ্যান্ডলারে দ্রুত ও সমৃদ্ধ এরর হ্যান্ডলিং
//!
//! ## Cargo.toml `[dependencies]` (এই ফাইলটি চালানোর জন্য প্রয়োজন):
//! ```toml
//! [dependencies]
//! anyhow = "1.0"
//! ```
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! একটি ওয়েব সার্ভার, CLI টুল, বা ডেটা পাইপলাইন (Binary/Application)-এ আপনার কাছে শত শত
//! ভিন্ন ভিন্ন এরর টাইপ (`io::Error`, `sqlx::Error`, `serde_json::Error`, `reqwest::Error`)
//! আসে। এগুলোর প্রতিটির জন্য কাস্টম Enum বানানো অবাস্তব। **`anyhow::Result<T>`** (যা মূলত
//! `Result<T, anyhow::Error>`) যেকোনো `Error + Send + Sync + 'static` টাইপকে `?` দিয়ে গ্রহণ করে
//! এবং `.context(...)` মেথড দিয়ে রিচ ডিবাগিং ট্রেইল তৈরি করে।
//!
//! ## `std` (`Box<dyn Error + Send + Sync>`) vs `anyhow::Error` তুলনা:
//! 1. **Pointer Size (Thin Pointer)**: `Box<dyn Error>` একটি **Fat Pointer** (16 bytes: data + vtable),
//!    কিন্তু `anyhow::Error` ভেতরে একটি কাস্টম VTable ব্যবহার করে **মাত্র 8 bytes (1 pointer)**!
//!    ফলে `Result<T, anyhow::Error>`-এ স্ট্যাক মেমরি ওভারহেড `Box<dyn Error>`-এর অর্ধেক।
//! 2. **`.context()` ও `.with_context()`**: `std`-তে বিল্ট-ইন কোনো এরর কনটেক্সট র্যাপার নেই;
//!    `anyhow` অনায়াসে লেয়ার-বাই-লেয়ার কনটেক্সট যোগ করে এবং `{:#}` বা `{:?}`-এ সম্পূর্ণ চেইন প্রিন্ট করে।
//! 3. **Backtrace Support**: এনভায়রনমেন্ট ভেরিয়েবল `RUST_BACKTRACE=1` থাকলে `anyhow` স্বয়ংক্রিয়ভাবে
//!    ব্যাকট্রেস ক্যাপচার করে।
//! 4. **Downcasting**: `err.downcast_ref::<MyError>()` দিয়ে প্রয়োজনে মূল এরর টাইপ বের করা যায়।

use anyhow::{anyhow, bail, ensure, Context, Result};
use std::fs;

/// সাধারণ একটি অ্যাপ্লিকেশন ফাংশন: `anyhow::Result<T>` ব্যবহার করে কোনো কাস্টম এরর Enum ছাড়াই।
fn read_worker_threads(config_path: &str) -> Result<usize> {
    // `.with_context(|| ...)` লেজি ক্লোজার ব্যবহার করে—কেবল Err হলেই স্ট্রিং ফরম্যাট হয়!
    let content = fs::read_to_string(config_path)
        .with_context(|| format!("কনফিগ ফাইল '{}' খুলতে ব্যর্থ", config_path))?;

    let first_line = content
        .lines()
        .next()
        .context("কনফিগ ফাইলটি সম্পূর্ণ খালি")?;

    let count: usize = first_line
        .trim()
        .parse()
        .with_context(|| format!("অবৈধ থ্রেড সংখ্যা '{}'", first_line))?;

    // `ensure!` হলো `if !cond { return Err(anyhow!(...)); }`-এর শর্টকাট
    ensure!(
        count > 0 && count <= 128,
        "থ্রেড সংখ্যা ১ থেকে ১২৮-এর মধ্যে হতে হবে, পাওয়া গেছে {}",
        count
    );

    Ok(count)
}

/// `bail!` ম্যাক্রো: শর্ত ব্যর্থ হলে তৎক্ষণাৎ এড-হক এররসহ রিটার্ন করা।
fn bootstrap_service(env: &str, config_path: &str) -> Result<()> {
    if env != "production" && env != "staging" {
        bail!("অজানা এনভায়রনমেন্ট '{}'; production বা staging প্রত্যাশিত", env);
    }

    let threads = read_worker_threads(config_path)
        .context("ওয়ার্কার পুল ইনিশিয়ালাইজেশন ব্যর্থ হয়েছে")?;

    println!("সার্ভিস চালু হয়েছে [env={}, threads={}]", env, threads);
    Ok(())
}

/// `anyhow!` ম্যাক্রো দিয়ে ডাইনামিক এরর তৈরি ও Option -> Result রূপান্তর।
fn parse_token(header: Option<&str>) -> Result<&str> {
    let raw = header.ok_or_else(|| anyhow!("Authorization হেডার অনুপস্থিত"))?;
    raw.strip_prefix("Bearer ")
        .ok_or_else(|| anyhow!("টোকেন অবশ্যই 'Bearer ' দিয়ে শুরু হতে হবে"))
}

fn main() {
    println!("=== anyhow Library Demo ===");

    if let Err(err) = bootstrap_service("production", "missing_threads.cfg") {
        // `{:?}` সম্পূর্ণ Causal Chain (এবং RUST_BACKTRACE=1 হলে ব্যাকট্রেস) প্রিন্ট করে
        println!("ডিবাগ রিপোর্ট:\n{:?}\n", err);
        // `{:#}` এক লাইনে বা কোলন-সেপারেটেড চেইন দেখায়
        println!("সংক্ষিপ্ত চেইন: {:#}", err);
    }

    match parse_token(Some("Basic xyz")) {
        Ok(tok) => println!("টোকেন: {}", tok),
        Err(e) => println!("অথেনটিকেশন এরর: {}", e),
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. কখনোই `.context(format!("... {}", x))` লিখবেন না! এটি Happy Path (Ok)-এও অযথা Heap-এ
//    String অ্যালোকেট করবে। এর বদলে সবসময় `.with_context(|| format!("... {}", x))` ব্যবহার করুন।
// ২. যদি আপনার অ্যাপ্লিকেশনের কোনো হ্যান্ডলারের নির্দিষ্ট কিছু এররে বিশেষ অ্যাকশন (যেমন HTTP 404 vs 500)
//    নিতে হয়, তবে সেই লেয়ারে `thiserror` ব্যবহার করে ডোমেইন এরর রাখুন এবং টপ-লেভেলে `anyhow` বা HTTP mapper রাখুন।
// ৩. `anyhow::Error` Size = 1 word (8 bytes on 64-bit), যেখানে `Box<dyn Error>` = 2 words (16 bytes)।
