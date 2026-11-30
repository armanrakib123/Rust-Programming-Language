//! # Buffered Reader in Rust
//!
//! এই মডিউলে আমরা `std::io::BufReader` নিয়ে আলোচনা করব। বড় ফাইল পড়ার সময় প্রতি বাইটে সিস্টেম কল (System Call) করা অত্যন্ত ব্যয়বহুল।
//! `BufReader` মেমোরিতে একটি বাফার মেইনটেইন করে ডিস্ক অ্যাক্সেস নাটকীয়ভাবে কমিয়ে দেয়।
//!
//! ## Core Concepts:
//! 1. `BufReader<R>`: যে কোনো `Read` টাইপের ওপর বাফারিং লেয়ার যোগ করে।
//! 2. `BufRead::read_line`: লাইন বাই লাইন ফাইল পড়ার জন্য অত্যন্ত কার্যকরী।
//! 3. Performance: সিস্টেম কলের সংখ্যা কমিয়ে CPU ও Disk I/O অপ্টিমাইজ করে।

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// একটি বড় ফাইল লাইন বাই লাইন প্রসেস করার ফাংশন
pub fn count_lines_in_file<P: AsRef<Path>>(path: P) -> io::Result<usize> {
    let file = File::open(path)?;
    // BufReader দিয়ে র্যাপ করা হচ্ছে (ডিফল্ট বাফার সাইজ ৮ কিলোবাইট)
    let reader = BufReader::new(file);
    
    let mut count = 0;
    // lines() ইটারেটর প্রতিটি লাইন Result<String, Error> হিসেবে রিটার্ন করে
    for line_result in reader.lines() {
        let _line = line_result?;
        count += 1;
    }
    
    Ok(count)
}

fn main() {
    println!("=== Rust Buffered Reader Demo ===");
    
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("faang_large_data.txt");
    
    // টেস্ট ফাইল তৈরি করা হচ্ছে
    {
        use std::io::Write;
        let mut file = File::create(&file_path).unwrap();
        writeln!(file, "Distributed Systems").unwrap();
        writeln!(file, "Consensus Algorithms (Raft/Paxos)").unwrap();
        writeln!(file, "Zero-cost abstractions").unwrap();
    }
    
    match count_lines_in_file(&file_path) {
        Ok(lines) => println!("ফাইলে মোট লাইনের সংখ্যা: {}", lines),
        Err(e) => eprintln!("ত্রুটি: {}", e),
    }
    
    let _ = std::fs::remove_file(file_path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_buf_reader_line_count() {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join("test_buf_reader.txt");
        
        {
            let mut file = File::create(&file_path).unwrap();
            writeln!(file, "Apple").unwrap();
            writeln!(file, "Google").unwrap();
            writeln!(file, "Meta").unwrap();
        }
        
        let count = count_lines_in_file(&file_path).unwrap();
        assert_eq!(count, 3);
        
        let _ = std::fs::remove_file(file_path);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. System Call Overhead: বারবার ছোট রিড করলে কার্নেল ও ইউজার স্পেসের মধ্যে কন্টেক্সট সুইচ বাড়ে। `BufReader` ব্লক বাই ব্লক রিড করে এই ওভারহেড দূর করে।
// 2. Memory vs Speed: ডিফল্ট বাফার সাইজ সাধারণত ৮KB হয়, যা বেশিরভাগ কাজের জন্য আদর্শ।
