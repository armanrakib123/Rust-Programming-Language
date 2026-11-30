//! # Directory Traversal in Rust
//!
//! এই মডিউলে আমরা ডিরেক্টরি ট্রাভার্সাল (Directory Traversal) বা ফোল্ডার স্ক্যানিং শিখব (`std::fs::read_dir`)।
//! ব্যাকএন্ড সিস্টেমে লগ অ্যানালাইসিস বা ফাইল ফাইন্ডারের জন্য এটি অপরিহার্য।
//!
//! ## Core Concepts:
//! 1. `fs::read_dir`: কোনো ফোল্ডারের ভেতরের এন্ট্রিগুলো ইটারেট করার জন্য।
//! 2. Recursive Traversal: সাব-ফোল্ডারে রিকার্সিভলি প্রবেশ করা।

use std::fs;
use std::io;
use std::path::Path;

/// ডিরেক্টরির সমস্ত ফাইল এবং ফোল্ডারের নাম প্রিন্ট করার ফাংশন
pub fn list_directory<P: AsRef<Path>>(path: P) -> io::Result<()> {
    if path.as_ref().is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            let file_type = entry.file_type()?;
            
            if file_type.is_dir() {
                println!("[DIR]  {:?}", path);
            } else {
                println!("[FILE] {:?}", path);
            }
        }
    }
    Ok(())
}

fn main() {
    println!("=== Rust Directory Traversal Demo ===");
    let current_dir = std::env::current_dir().unwrap();
    println!("বর্তমান ডিরেক্টরির কন্টেন্ট:");
    
    if let Err(e) = list_directory(&current_dir) {
        eprintln!("ডিরেক্টরি পড়তে সমস্যা হয়েছে: {}", e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_directory() {
        let temp_dir = std::env::temp_dir();
        let res = list_directory(&temp_dir);
        assert!(res.is_ok());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Symbolic Links: বড় ডিরেক্টরি স্ক্যান করার সময় সাইক্লিক সিম্বলিক লিংক (Cyclic symlinks) ইনফিনিট লুপ তৈরি করতে পারে। প্রোডাকশন কোডে ভিজিট করা পাথ ট্র্যাক করতে হয় (DFS/BFS with visited set)।
