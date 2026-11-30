//! # Standard Input Handling in Rust
//!
//! এই মডিউলে আমরা কন্সোল থেকে യൂজার ইনপুট (Standard Input) রিড করা শিখব (`std::io::stdin`)।
//! সিএলআই (CLI) টুলস এবং ইন্টারঅ্যাক্টিভ ব্যাকএন্ড ইউটিলিটি তৈরির জন্য এটি জরুরি।
//!
//! ## Core Concepts:
//! 1. `io::stdin().read_line`: ইউজারের টাইপ করা লাইন স্ট্রিংয়ে ক্যাপচার করা।
//! 2. Trimming: ইনপুটের সাথে আসা নিউলাইন (`\n` বা `\r\n`) রিমুভ করা।

use std::io;

/// ইউজার থেকে নাম নিয়ে গ্রেটিং প্রিন্ট করার ফাংশন
pub fn greet_user<R: io::BufRead, W: io::Write>(mut reader: R, mut writer: W) -> io::Result<()> {
    writeln!(writer, "আপনার নাম লিখুন:")?;
    writer.flush()?;
    
    let mut input = String::new();
    reader.read_line(&mut input)?;
    
    let name = input.trim();
    writeln!(writer, "স্বাগতম, {}! FAANG ইন্টারভিউ প্রিপারেশন সফল হোক।", name)?;
    
    Ok(())
}

fn main() {
    println!("=== Rust Standard Input Handling Demo ===");
    // রিয়েল অ্যাপ্লিকেশনের জন্য std::io::stdin() এবং std::io::stdout() ব্যবহার করা হয়।
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    
    // ডেমোর জন্য প্রিন্ট করা হচ্ছে
    println!("কন্সোল ইনপুট মডিউল লোড হয়েছে।");
    let _ = greet_user(stdin.lock(), &mut stdout);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_greet_user() {
        let input = Cursor::new(b"Tanvir\n");
        let mut output = Vec::new();
        
        greet_user(input, &mut output).unwrap();
        
        let result_str = String::from_utf8(output).unwrap();
        assert!(result_str.contains("Tanvir"));
        assert!(result_str.contains("স্বাগতম"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Stdin Lock: পারফরম্যান্স বাড়ানোর জন্য `io::stdin().lock()` ব্যবহার করা হয়, যা বারবার লক একুইজিশন ওভারহেড কমায়।
// 2. UTF-8 Validation: স্ট্যান্ডার্ড ইনপুট বাইট ফর্ম্যাটে আসে, যা Rust-এ স্ট্রিংয়ে রূপান্তর করার সময় UTF-8 ভ্যালিডেশন চেক করা হয়।
