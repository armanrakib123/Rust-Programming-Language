//! # File Append Operations in Rust
//!
//! এই মডিউলে আমরা শিখব কিভাবে বিদ্যমান ফাইল না মুছে ফাইলের শেষে নতুন ডেটা অ্যাপেন্ড (Append) করতে হয়।
//! লগিং সিস্টেম (Logging Systems) এবং ইভেন্ট সোর্সিং (Event Sourcing)-এর জন্য এটি অপরিহার্য।
//!
//! ## Core Concepts:
//! 1. `std::fs::OpenOptions`: ফাইল ওপেন করার সময় বিভিন্ন ফ্ল্যাগ সেট করতে ব্যবহৃত হয় (যেমন: `append(true)`, `create(true)`)।
//! 2. Append Mode: কার্সার সবসময় ফাইলের শেষে পজিশন করে, ফলে আগের ডেটা ওভাররাইট হয় না।

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;

/// একটি ফাইলের শেষে নতুন লগ বা ডেটা অ্যাপেন্ড করার ফাংশন
pub fn append_to_file<P: AsRef<Path>>(path: P, line: &str) -> io::Result<()> {
    // OpenOptions দিয়ে অ্যাপেন্ড মোড কনফিগার করা হচ্ছে
    let mut file = OpenOptions::new()
        .create(true)   // ফাইল না থাকলে তৈরি করবে
        .append(true)   // শেষের দিকে ডেটা যোগ করবে
        .open(path)?;
        
    writeln!(file, "{}", line)?;
    
    Ok(())
}

fn main() {
    println!("=== Rust File Append Operations Demo ===");
    
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("faang_audit_log.txt");
    
    // প্রথম লগ এন্ট্রি
    append_to_file(&file_path, "[INFO] System initialized at boot.").unwrap();
    // দ্বিতীয় লগ এন্ট্রি
    append_to_file(&file_path, "[WARN] High memory utilization detected (85%).").unwrap();
    
    // ফাইল কন্টেন্ট চেক করা
    let content = std::fs::read_to_string(&file_path).unwrap();
    println!("ফাইল অ্যাপেন্ড করার পর কন্টেন্ট:\n{}", content);
    
    // ক্লিনআপ
    let _ = std::fs::remove_file(file_path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_operations() {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join("test_append.log");
        
        // ক্লিন আপ জাস্ট ইন কেস
        let _ = std::fs::remove_file(&file_path);
        
        append_to_file(&file_path, "Line 1").unwrap();
        append_to_file(&file_path, "Line 2").unwrap();
        
        let content = std::fs::read_to_string(&file_path).unwrap();
        assert!(content.contains("Line 1"));
        assert!(content.contains("Line 2"));
        
        let _ = std::fs::remove_file(file_path);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Concurrency: একাধিক থ্রেড একই ফাইলে অ্যাপেন্ড করলে রেস কন্ডিশন হতে পারে। ওপরে ফাইল লক (`fs2` বা OS-level locking) অথবা চ্যানেল பேসড সিঙ্গল রাইটার প্যাটার্ন ব্যবহার করতে হয়।
// 2. Performance: প্রতিবার রাইটে ডিস্ক আই/ও এড়াতে `BufWriter` ব্যবহার করা উচিত।
