//! # Path and PathBuf in Rust
//!
//! এই মডিউলে আমরা ক্রস-প্লাটফর্ম ফাইল পাথ ম্যানিপুলেশন নিয়ে আলোচনা করব (`std::path::Path` এবং `std::path::PathBuf`)।
//! উইন্ডোজ (`\`) এবং লিনাক্স/ম্যাক (`/`) এর পাথ সেপারেটর আলাদা হওয়ায় Rust-এর পাথ হ্যান্ডলিং অত্যন্ত শক্তিশালী।
//!
//! ## Core Concepts:
//! 1. `Path`: একটি বরোড (borrowed) পাথ স্লাইস (স্ট্রিং স্লাইস `&str`-এর মতো)।
//! 2. `PathBuf`: একটি ওনড (owned) এবং মিউটেবল পাথ বাফার (`String`-এর মতো)।
//! 3. `.join()`: সেফলি দুটি পাথ বা ফোল্ডার কম্বাইন করা।

use std::path::{Path, PathBuf};

/// পাথ ম্যানিপুলেশন ডেমো ফাংশন
pub fn build_project_path(base: &str, subfolder: &str, filename: &str) -> PathBuf {
    let mut path = PathBuf::from(base);
    path.push(subfolder);
    path.push(filename);
    path.set_extension("rs"); // এক্সটেনশন পরিবর্তন করা
    path
}

fn main() {
    println!("=== Rust Path and PathBuf Demo ===");
    
    let full_path = build_project_path("/var/log", "app", "server");
    println!("জেনারেটেড পাথ: {:?}", full_path);
    
    let path_slice: &Path = full_path.as_path();
    if let Some(file_name) = path_slice.file_name() {
        println!("ফাইলের নাম: {:?}", file_name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pathbuf_building() {
        let p = build_project_path("/home/user", "src", "main");
        assert!(p.ends_with("main.rs"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. String vs Path: ফাইল পাথ ম্যানিপুলেশনের জন্য সাধারণ `String` ব্যবহার করা বিপজ্জনক হতে পারে কারণ উইন্ডোজ এবং ইউনিক্সের এনকোডিং আলাদা (`OsStr`)। সবসময় `Path` এবং `PathBuf` ব্যবহার করা উচিত।
