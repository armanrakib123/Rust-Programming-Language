//! # File Read Basics in Rust
//!
//! এই মডিউলে আমরা Rust-এর স্ট্যান্ডার্ড লাইব্রেরি (`std::fs` এবং `std::io`) ব্যবহার করে বেসিক ফাইল রিডিং (File Reading) অপারেশন শিখব।
//! FAANG ইন্টারভিউতে সিস্টেম ডিজাইন এবং লো-লেভেল I/O হ্যান্ডলিংয়ের জন্য ফাইল অপারেশন খুব গুরুত্বপূর্ণ।
//!
//! ## Core Concepts:
//! 1. `std::fs::File`: ফাইল ওপেন করার জন্য ব্যবহৃত হয়।
//! 2. `std::io::Read`: ফাইল থেকে বাইট পড়ার ট্রেইট (Trait)।
//! 3. Error Handling: `std::io::Result` ব্যবহার করে I/O এরর হ্যান্ডেল করা।
//! 4. Memory Safety: ফাইল হ্যান্ডেলগুলো অটোমেটিক ড্রপ (Drop) হয় যখন তারা স্কোপের বাইরে চলে যায় (RAII pattern)।

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// একটি ফাইল সম্পূর্ণ পড়ার ফাংশন।
/// এটি ফাইল থেকে সমস্ত কন্টেন্ট একটি `String`-এ রিড করে রিটার্ন করে।
pub fn read_file_to_string<P: AsRef<Path>>(path: P) -> io::Result<String> {
    // ফাইল ওপেন করা হচ্ছে (Read-only মোডে)
    let mut file = File::open(path)?;
    
    // একটি খালি স্ট্রিং তৈরি করা হচ্ছে যেখানে ডেটা লোড হবে
    let mut contents = String::new();
    
    // ফাইল থেকে স্ট্রিং-এ ডেটা পড়া হচ্ছে
    file.read_to_string(&mut contents)?;
    
    Ok(contents)
}

/// নির্দিষ্ট সাইজের বাফারে ফাইল পড়ার ফাংশন (Byte-level reading)
pub fn read_file_bytes<P: AsRef<Path>>(path: P, max_bytes: usize) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut buffer = vec![0u8; max_bytes];
    
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    
    Ok(buffer)
}

fn main() {
    println!("=== Rust File Read Basics Demo ===");
    
    // সাময়িক ফাইল তৈরি করে টেস্ট করা যাক
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("faang_rust_test_read.txt");
    
    // টেস্ট ফাইল রাইট করা
    {
        use std::io::Write;
        let mut f = File::create(&file_path).expect("ফাইল তৈরি করা সম্ভব হয়নি");
        f.write_all(b"Hello FAANG Engineers! Welcome to Rust File IO.").expect("রাইট করতে সমস্যা হয়েছে");
    }
    
    // ফাইল রিড করা
    match read_file_to_string(&file_path) {
        Ok(content) => println!("ফাইল কন্টেন্ট সফলভাবে পড়া হয়েছে: '{}'", content),
        Err(e) => eprintln!("ফাইল পড়তে গিয়ে এরর এসেছে: {}", e),
    }
    
    // ক্লিনআপ
    let _ = std::fs::remove_file(file_path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_read_file_to_string() {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join("test_read_string.txt");
        
        {
            let mut file = File::create(&file_path).unwrap();
            file.write_all(b"System Design & Rust").unwrap();
        }
        
        let result = read_file_to_string(&file_path);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "System Design & Rust");
        
        let _ = std::fs::remove_file(file_path);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Resource Leakage: Rust-এ RAII-র কারণে ফাইল হ্যান্ডেল স্কোপ শেষ হলে নিজে থেকেই ক্লোজ (`drop`) হয়, ফলে C/C++ এর মতো মেমোরি বা ফাইল ডিস্ক্রিপ্টর লিক হওয়ার সম্ভাবনা থাকে না।
// 2. Large Files: বিশাল ফাইল কখনো একবারে `read_to_string`-এ মেমোরিতে লোড করা উচিত নয় (Out of Memory error হতে পারে)। এর জন্য `BufReader` এবং chunks ব্যবহার করতে হয়।
// 3. Error Propagation: `?` অপারেটর ব্যবহার করে খুব সুন্দরভাবে I/O এরর প্রোপাগेट করা যায়।
