//! # Buffered Writer in Rust
//!
//! এই মডিউলে আমরা `std::io::BufWriter` নিয়ে আলোচনা করব। প্রতিবার ছোট ছোট ডেটা ফাইলে লেখার সময় ডিস্ক আই/ও এড়াতে `BufWriter` মেমোরি বাফারে ডেটা জমিয়ে রেখে একবারে ডিস্কে লেখে।
//!
//! ## Core Concepts:
//! 1. `BufWriter<W>`: রাইটিং অপারেশন অপ্টিমাইজ করে।
//! 2. Drop Flush: `BufWriter` ড্রপ হওয়ার সময় অটোমেটিক ফ্লাশ করে, তবে এরর হ্যান্ডলিংয়ের জন্য এক্সপ্লিসিটলি `flush()` কল করা প্রফেশনাল স্ট্যান্ডার্ড।

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// একটি বড় লিস্ট বাফার্ড রাইটার ব্যবহার করে ফাইলে লেখার ফাংশন
pub fn write_lines_buffered<P: AsRef<Path>>(path: P, items: &[&str]) -> io::Result<()> {
    let file = File::create(path)?;
    // BufWriter দিয়ে র‍্যাপ করা হচ্ছে
    let mut writer = BufWriter::new(file);
    
    for item in items {
        writeln!(writer, "{}", item)?;
    }
    
    // বাফারে জমে থাকা ডেটা ডিস্কে ফ্লাশ করা হচ্ছে
    writer.flush()?;
    
    Ok(())
}

fn main() {
    println!("=== Rust Buffered Writer Demo ===");
    
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("faang_buffered_write.txt");
    
    let topics = vec![
        "Distributed Hash Tables",
        "Load Balancing",
        "Rate Limiting",
        "Circuit Breakers",
    ];
    
    match write_lines_buffered(&file_path, &topics) {
        Ok(()) => println!("সফলভাবে বাফার্ড রাইটিং সম্পন্ন হয়েছে!"),
        Err(e) => eprintln!("রাইটিং এরর: {}", e),
    }
    
    let content = std::fs::read_to_string(&file_path).unwrap();
    println!("ফাইল কন্টেন্ট:\n{}", content);
    
    let _ = std::fs::remove_file(file_path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffered_writer() {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join("test_buf_writer.txt");
        
        let data = vec!["Node 1", "Node 2", "Node 3"];
        write_lines_buffered(&file_path, &data).unwrap();
        
        let content = std::fs::read_to_string(&file_path).unwrap();
        assert!(content.contains("Node 1"));
        assert!(content.contains("Node 3"));
        
        let _ = std::fs::remove_file(file_path);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Flush on Drop Warning: `BufWriter` যখন স্কোপের বাইরে যায় (drop), তখন যদি ফ্লাশ করার সময় এরর হয়, তবে সেই এরর সাইলেন্টলি ইগনোর হতে পারে। তাই প্রোডাকশন কোডে ড্রপের আগে নিজে `flush()` কল করে এরর চেক করা উচিত।
