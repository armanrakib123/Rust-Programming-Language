//! # 008: File Resource Management (`std::fs::File`, `BufWriter`, ও RAII File Safety)
//!
//! অপারেটিং সিস্টেমে প্রতিটি প্রসেসের জন্য খোলা ফাইল (File Descriptors / Handles) সংখ্যা সীমিত (`ulimit -n`)।
//! Rust-এ `std::fs::File` একটি RAII wrapper যা OS file handle ধারণ করে এবং স্কোপ শেষে `close()` কল করে।
//! তবে `BufWriter<File>` ব্যবহার করলে একটি সূক্ষ্ম বিষয় আছে: **Drop-এর ভেতরের flush error চুপচাপ উপেক্ষা করা হয়**!
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Buffered I/O-তে `flush()` ব্যর্থ হলে (যেমন Disk full `ENOSPC`) ডেটা হারাতে পারে যদি না `flush()` explicitly চেক করা হয়।
//! - Atomic File Write (Temp file -> flush -> sync_all -> rename) হলো প্রোডাকশন-গ্রেড ডেটা সেফটির মানদণ্ড।

use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// RAII Temporary File Guard: টেস্ট বা ফাংশন শেষ হলে ফাইলটি ডিস্ক থেকে মুছে ফেলে।
struct TempFileGuard {
    path: PathBuf,
}

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        // Best-effort cleanup: Drop-এ panic করা যাবে না, তাই `let _ = ...` ব্যবহার করা নিরাপদ
        let _ = fs::remove_file(&self.path);
    }
}

/// নিরাপদে Buffered ফাইল লেখা: `flush()` এবং `sync_all()` explicitly চেক করা হচ্ছে!
fn write_lines_safely(path: &Path, lines: &[&str]) -> io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    for line in lines {
        writeln!(writer, "{}", line)?;
    }

    // অত্যন্ত গুরুত্বপূর্ণ: Drop-এর ওপর ভরসা না করে ম্যানুয়ালি `flush()` ও `into_inner()` চেক করুন!
    writer.flush()?;
    let file = writer.into_inner().map_err(|e| e.into_error())?;
    file.sync_all()?; // OS page cache থেকে ডিস্কে স্থায়ীভাবে সেভ নিশ্চিত করে
    Ok(()) // এখানে `file` স্কোপ থেকে বের হয়ে স্বয়ংক্রিয়ভাবে close হয়
}

fn read_lines_safely(path: &Path) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().collect()
}

fn main() -> io::Result<()> {
    let temp_path = env::temp_dir().join("rust_raii_file_demo.txt");
    let guard = TempFileGuard::new(temp_path);

    write_lines_safely(
        guard.path(),
        &["লাইন ১: Rust RAII", "লাইন ২: Safe Buffered I/O"],
    )?;

    let lines = read_lines_safely(guard.path())?;
    println!("ফাইল থেকে পড়া লাইনসমূহ: {:?}", lines);

    // main শেষ হলে `guard` ড্রপ হবে এবং টেম্পোরারি ফাইলটি অটোমেটিক ডিলিট হয়ে যাবে!
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_read_and_auto_cleanup() {
        let path = env::temp_dir().join("rust_raii_test_cleanup.txt");
        {
            let guard = TempFileGuard::new(path.clone());
            write_lines_safely(guard.path(), &["alpha", "beta"]).unwrap();
            let read_back = read_lines_safely(guard.path()).unwrap();
            assert_eq!(read_back, vec!["alpha", "beta"]);
            assert!(path.exists());
        } // guard এখানে ড্রপ হয়
        assert!(!path.exists());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. প্রশ্ন: `BufWriter<File>`-এ কেন শুধু `Drop`-এর ওপর নির্ভর করা বিপজ্জনক?
//    উত্তর: `BufWriter::drop` ভেতরের বাফার flush করে ঠিকই, কিন্তু I/O error হলে তা রিটার্ন করতে পারে না
//    (`drop` রিটার্ন টাইপ `()`)! তাই ডিস্ক পূর্ণ হলে চুপচাপ ডেটা হারিয়ে যাবে। সর্বদা `writer.flush()?` কল করুন।
// ২. কনফিগ বা ডেটাবেস ফাইল আপডেট করার সময় সরাসরি ওভাররাইট না করে নতুন temp ফাইলে লিখে `fs::rename`
//    করলে crash হলেও পুরনো ফাইল অক্ষত থাকে (Atomic Write)।
