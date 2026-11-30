//! # 007: `'static` Lifetime (স্ট্যাটিক লাইফটাইম ও `T: 'static` বিভ্রান্তি)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ `'static` হলো সবচেয়ে বেশি ভুল বোঝা concept-গুলোর একটি। বিশেষ করে `tokio::spawn`
//! বা `std::thread::spawn`-এ `F: Send + 'static` bound দেখলে অনেকেই ভাবেন সব ডেটা `const` বা
//! global হতে হবে—যা একদমই সত্য নয়!
//!
//! ## Core Concepts (দুটি সম্পূর্ণ ভিন্ন অর্থ):
//! 1. **Reference Lifetime (`&'static T`)**: এই reference-টি প্রোগ্রামের শুরু থেকে শেষ পর্যন্ত
//!    (binary-এর read-only data segment `.rodata` বা `Box::leak`-এ) valid থাকে।
//! 2. **Trait Bound (`T: 'static`)**: এর মানে `T` কোনো non-static (অস্থায়ী) reference ধারণ করে না!
//!    অর্থাৎ `String`, `i32`, `Vec<u8>` সবই `T: 'static` satisfy করে, কারণ এগুলো owned data—
//!    যদিও এগুলো runtime-এ drop হতে পারে!

use std::thread;

/// `.rodata` সেগমেন্টে থাকা string literal-এর lifetime সর্বদা `'static`।
const APP_VERSION: &'static str = "v2.4.0-prod";

/// `T: 'static` trait bound-এর প্রমাণ: owned `String` runtime-এ তৈরি ও drop হলেও `T: 'static` পাস করে!
fn require_static_bound<T: std::fmt::Debug + 'static>(item: T) {
    println!("Owned or static item accepted by 'static bound: {:?}", item);
}

/// `std::thread::spawn` কেন `'static` চায়? কারণ নতুন thread মূল thread-এর stack frame-এর
/// চেয়ে বেশি সময় বাঁচতে পারে; তাই কোনো local stack reference (`&local`) সেখানে পাঠানো নিরাপদ নয়।
fn spawn_with_owned_data(msg: String) -> String {
    let handle = thread::spawn(move || {
        // `msg` move হয়ে নতুন thread-এর মালিকানায় চলে এসেছে (`String: 'static`)
        format!("Worker processed: {}", msg)
    });
    handle.join().expect("Thread panicked")
}

/// Runtime-এ `Box::leak` ব্যবহার করে `'static` reference তৈরি (সতর্কতা: এটি ইচ্ছাকৃত memory leak)।
/// কেবল singleton configuration বা এককালীন init-এর জন্য ব্যবহৃত হয়।
fn create_leaked_config(name: &str) -> &'static str {
    let boxed: Box<str> = name.to_uppercase().into_boxed_str();
    Box::leak(boxed)
}

fn main() {
    println!("=== 007: 'static Lifetime ===");
    println!("App Version: {}", APP_VERSION);

    let dynamic_str = String::from("Runtime Allocated String");
    // `dynamic_str` runtime-এ drop হবে, তবুও এটি `T: 'static` শর্ত পূরণ করে!
    require_static_bound(dynamic_str);

    let thread_res = spawn_with_owned_data(String::from("Async Job #42"));
    println!("{}", thread_res);

    let leaked: &'static str = create_leaked_config("prod_region_us_east");
    println!("Leaked static str: {}", leaked);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_owned_satisfies_static_bound() {
        let v = vec![1, 2, 3];
        require_static_bound(v); // কোনো reference না থাকায় `Vec<i32>: 'static`
    }

    #[test]
    fn test_thread_spawn_owned() {
        let out = spawn_with_owned_data(String::from("test"));
        assert_eq!(out, "Worker processed: test");
    }

    #[test]
    fn test_box_leak_static() {
        let s: &'static str = create_leaked_config("faang");
        assert_eq!(s, "FAANG");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Google/Meta Rust Interview Question: "`String` কি `'static`?"
//    সঠিক উত্তর: "`String` type হিসেবে `T: 'static` bound satisfy করে, কারণ এতে কোনো অস্থায়ী
//    reference নেই। কিন্তু `&String` (একটি local string-এর reference)-এর lifetime `'static` নয়।"
// 2. Common Pitfall: Compiler যখন `borrowed value does not live long enough; requires 'static` বলে,
//    তখন অন্ধভাবে `&'static` খোঁজার বদলে `.clone()` করে owned data পাঠানো অথবা `Arc<T>` ব্যবহার করা উচিত।
// 3. `Box::leak` কেবল startup-এ একবার ব্যবহার করা নিরাপদ; request loop-এ ব্যবহার করলে OOM (Out of Memory) হবে!
