//! # 001: Hello World in Rust (রাস্টে প্রথম প্রোগ্রাম ও এন্ট্রিপয়েন্ট)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! একটি প্রোগ্রামের এন্ট্রিপয়েন্ট (`fn main()`), ম্যাক্রো (`println!`), এবং এক্সিট স্ট্যাটাস
//! (`ExitCode` / `Result<(), E>`) কীভাবে OS কার্নেলের সাথে ইন্টারঅ্যাক্ট করে—তা সিস্টেম প্রোগ্রামিংয়ে
//! মৌলিক ভিত্তি তৈরি করে।
//!
//! ## Core Concepts
//! - `fn main()`: প্রোগ্রামের প্রধান এন্ট্রিপয়েন্ট; অপারেটিং সিস্টেম এখান থেকেই এক্সিকিউশন শুরু করে।
//! - `!` (Bang operator): `println!` কোনো সাধারণ ফাংশন নয়, এটি একটি **Declarative Macro**,
//!   যা কম্পাইল-টাইমে ফরম্যাট স্ট্রিং ও আর্গুমেন্টের সংখ্যা ভ্যালিডেট করে!
//! - Zero-overhead safety: ফরম্যাট প্লেসহোল্ডার (`{}`) ও আর্গুমেন্ট না মিললে কম্পাইলার এরর দেয়।

use std::process::ExitCode;

/// কাস্টম গ্রিটিং মেসেজ জেনারেট করে (Pure function—সহজে টেস্টযোগ্য)।
fn build_greeting(target: &str) -> String {
    let clean = target.trim();
    if clean.is_empty() {
        String::from("Hello, World!")
    } else {
        format!("Hello, {}! Welcome to Rust Systems Engineering.", clean)
    }
}

/// Rust-এ `main()` শুধু `()` নয়, বরং `ExitCode` বা `Result<(), E>` রিটার্ন করতে পারে।
/// প্রোডাকশন CLI টুলে অ-শূন্য exit code রিটার্ন করা অত্যন্ত জরুরি।
fn main() -> ExitCode {
    let greeting = build_greeting("FAANG Engineer");
    println!("{}", greeting);

    // ExitCode::SUCCESS মানে OS-কে `0` রিটার্ন করা
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_greeting_on_empty_input() {
        assert_eq!(build_greeting(""), "Hello, World!");
        assert_eq!(build_greeting("   "), "Hello, World!");
    }

    #[test]
    fn test_custom_greeting() {
        let msg = build_greeting("Google");
        assert!(msg.contains("Hello, Google!"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Macro vs Function: `println!` কেন ফাংশন নয়? কারণ Rust-এ C-এর মতো variadic function
//    (অনির্দিষ্ট সংখ্যক আর্গুমেন্ট) নেই। ম্যাক্রো compile-time-এ format string পরীক্ষা করে
//    type-safety নিশ্চিত করে (C-এর `printf` format-string vulnerability এখানে অসম্ভব!)।
// 2. Entrypoint Pitfall: `fn main()`-এ `Result<(), Box<dyn Error>>` রিটার্ন করলে এরর হলে
//    প্রোগ্রাম stderr-এ `{:?}` প্রিন্ট করে exit code 1 দেয়।
