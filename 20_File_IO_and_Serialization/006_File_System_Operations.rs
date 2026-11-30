//! # File System Operations in Rust
//!
//! এই মডিউলে আমরা ফাইল সিস্টেমের মেটাডাটা, ফাইল রিমুভাল, রিনেম এবং কপি অপারেশন নিয়ে কাজ করব (`std::fs` মডিউল)।
//!
//! ## Core Concepts:
//! 1. `std::fs::metadata`: ফাইলের সাইজ, পার্মিশন এবং মডিফিকেশন টাইম জানা।
//! 2. `std::fs::rename` & `std::fs::copy`: ফাইল মুভ, রিনেম এবং কপি করা।
//! 3. `std::fs::remove_file`: ফাইল ডিলিট করা।

use std::fs;
use std::io;
use std::path::Path;

/// ফাইলের সাইজ এবং মেটাডাটা চেক করার ফাংশন
pub fn get_file_size<P: AsRef<Path>>(path: P) -> io::Result<u64> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

/// ফাইল সেফলি রিনেম বা মুভ করার ফাংশন
pub fn rename_file<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<()> {
    fs::rename(from, to)?;
    Ok(())
}

fn main() {
    println!("=== Rust File System Operations Demo ===");
    
    let temp_dir = std::env::temp_dir();
    let original = temp_dir.join("original_config.json");
    let renamed = temp_dir.join("production_config.json");
    
    // ফাইল তৈরি করা
    fs::write(&original, "{\"cluster\": \"us-west-2\"}").unwrap();
    
    // সাইজ চেক
    match get_file_size(&original) {
        Ok(size) => println!("ফাইলের সাইজ: {} বাইট", size),
        Err(e) => eprintln!("মেটাডাটা রিড এরর: {}", e),
    }
    
    // রিনেম করা
    rename_file(&original, &renamed).unwrap();
    println!("ফাইল সফলভাবে রিনেম করা হয়েছে!");
    
    // ক্লিনআপ
    let _ = fs::remove_file(renamed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_operations() {
        let temp_dir = std::env::temp_dir();
        let p1 = temp_dir.join("fs_test_1.txt");
        let p2 = temp_dir.join("fs_test_2.txt");
        
        fs::write(&p1, "FAANG System Design").unwrap();
        assert_eq!(get_file_size(&p1).unwrap(), 19);
        
        rename_file(&p1, &p2).unwrap();
        assert!(!p1.exists());
        assert!(p2.exists());
        
        let _ = fs::remove_file(p2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Atomicity of Rename: `std::fs::rename` অপারেটিং সিস্টেম লেভেলে অ্যাটমিক (atomic) অপারেশন নিশ্চিত করে, ফলে ডেটা করাপশন রোধ করতে কনফিগারেশন আপডেট বা ক্যাশ রাইটে এটি বহুল ব্যবহৃত হয়।
