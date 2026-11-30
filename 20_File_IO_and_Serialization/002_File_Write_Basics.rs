//! # File Write Basics in Rust
//!
//! এই মডিউলে আমরা শিখব কিভাবে Rust-এ ফাইল ক্রিয়েট এবং রাইট (File Creation & Writing) করতে হয়।
//! প্রোডাকশন সিস্টেমে লগ রাইটিং, ক্যাশিং বা স্টেট পার্সিস্টেন্সের জন্য এটি অত্যন্ত জরুরি।
//!
//! ## Core Concepts:
//! 1. `std::fs::File::create`: নতুন ফাইল তৈরি করে অথবা বিদ্যমান ফাইলকে ট্রাঙ্কেট (Truncate/Overwrite) করে।
//! 2. `std::io::Write`: বাইট বা স্ট্রিং লেখার জন্য ব্যবহৃত ট্রেইট।
//! 3. Flushing: বাফার্ড রাইটিংয়ে ডেটা ডিস্কে ফ্লাশ করা নিশ্চিত করা।

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

/// একটি স্ট্রিং ডেটা ফাইলে লেখার ফাংশন (পুরো ফাইল ওভাররাইট করবে)
pub fn write_string_to_file<P: AsRef<Path>>(path: P, content: &str) -> io::Result<()> {
    // ফাইল তৈরি করা হচ্ছে (Create / Truncate mode)
    let mut file = File::create(path)?;
    
    // স্ট্রিং এর বাইটগুলো ফাইলে রাইট করা হচ্ছে
    file.write_all(content.as_bytes())?;
    
    // ডিস্কে ডেটা পার্সিস্ট করা নিশ্চিত করার জন্য flush কল করা ভালো practice
    file.flush()?;
    
    Ok(())
}

fn main() {
    println!("=== Rust File Write Basics Demo ===");
    
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("faang_rust_test_write.txt");
    
    let sample_data = "Google Software Engineering Standard: Zero-cost abstractions & Memory Safety.";
    
    match write_string_to_file(&file_path, sample_data) {
        Ok(()) => println!("সফলভাবে ফাইলে ডেটা লেখা হয়েছে: {:?}", file_path),
        Err(e) => eprintln!("ফাইল রাইট করার সময় ত্রুটি ঘটেছে: {}", e),
    }
    
    // ক্লিনআপ
    let _ = std::fs::remove_file(file_path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_write_string_to_file() {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join("test_write_basics.txt");
        
        let text = "Hello FAANG World!";
        let write_res = write_string_to_file(&file_path, text);
        assert!(write_res.is_ok());
        
        let read_back = fs::read_to_string(&file_path).unwrap();
        assert_eq!(read_back, text);
        
        let _ = fs::remove_file(file_path);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Truncation Behavior: `File::create` বিদ্যমান ফাইলের সমস্ত কন্টেন্ট মুছে ফেলে (Truncate to length 0)। যদি আগের ডেটা রাখতে চান, তবে Append মোড ব্যবহার করতে হবে।
// 2. Atomic Writes: প্রোডাকশনে কনকারেন্ট রাইট এড়াতে এবং ক্র্যাশ রেজিস্ট্যান্সের জন্য আগে একটি `.tmp` ফাইলে লিখে পরে রিনেম (Rename) করা হয় (Atomic file replacement)।
