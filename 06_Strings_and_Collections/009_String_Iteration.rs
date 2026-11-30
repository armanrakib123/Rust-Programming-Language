//! # 009: String Iteration (`chars`, `bytes`, `char_indices`, `lines`, `split_whitespace`)
//!
//! এই ফাইলে `String` ও `&str`-এর ওপর iteration করার সবচেয়ে দ্রুত এবং idiomatic উপায়গুলো দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Text processing, Lexer/Tokenizer ও Log analyzer লেখার সময় Zero-allocation iterators (`lines`, `split`, `char_indices`) অত্যন্ত দ্রুত কাজ করে।
//! - ASCII-only কাজে `.bytes()` ব্যবহার করলে UTF-8 decoding overhead বাঁচে।
//!
//! ## Core Concepts:
//! - `.chars()`: Unicode scalar value (`char`) iterator দেয়।
//! - `.bytes()`: Raw byte (`u8`) iterator দেয় (ASCII parsing-এর জন্য দ্রুততম)।
//! - `.char_indices()`: `(byte_index, char)` tuple দেয়—in-place slicing-এর জন্য অপরিহার্য।

/// Two-pointer বা Char-iterator দিয়ে Palindrome যাচাই (ASCII case-insensitive)
pub fn is_alphanumeric_palindrome(s: &str) -> bool {
    let mut iter = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| c.to_ascii_lowercase());

    // DoubleEndedIterator-এর মাধ্যমে সামনে ও পেছন থেকে একসাথে পড়া (O(n) time, O(1) space!)
    while let (Some(front), Some(back)) = (iter.next(), iter.next_back()) {
        if front != back {
            return false;
        }
    }
    true
}

/// প্রতিটি শব্দের byte range সহ Tokenize করে (Zero heap allocation)
pub fn find_word_spans(text: &str) -> Vec<(usize, &str)> {
    let mut spans = Vec::new();
    let mut word_start: Option<usize> = None;

    for (idx, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(start) = word_start.take() {
                spans.push((start, &text[start..idx]));
            }
        } else if word_start.is_none() {
            word_start = Some(idx);
        }
    }
    if let Some(start) = word_start {
        spans.push((start, &text[start..]));
    }
    spans
}

fn main() {
    let sample = "Rust 🚀 বাংলা";

    print!("Chars: ");
    for ch in sample.chars() {
        print!("[{}] ", ch);
    }
    println!();

    // char_indices দিয়ে byte offset দেখা
    println!("Char indices:");
    for (byte_idx, ch) in "কRust".char_indices() {
        println!("  byte {} -> '{}'", byte_idx, ch);
    }

    // Multi-line log iteration (`lines()` `\n` এবং `\r\n` উভয়ই handle করে)
    let multiline = "ERROR: timeout\r\nINFO: retried\nWARN: slow query";
    for (line_no, line) in multiline.lines().enumerate() {
        println!("Line {}: {}", line_no + 1, line);
    }

    // Word splitting
    let sentence = "   google   meta   amazon  ";
    let words: Vec<&str> = sentence.split_whitespace().collect();
    println!("Words: {:?}", words);

    // Palindrome চেক (O(1) extra space)
    let p = "A man, a plan, a canal: Panama";
    println!("Is palindrome? {}", is_alphanumeric_palindrome(p));

    // Token spans
    println!("Spans: {:?}", find_word_spans("rust is fast"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palindrome_o1_space() {
        assert!(is_alphanumeric_palindrome("RaceCar"));
        assert!(is_alphanumeric_palindrome("A man, a plan, a canal: Panama"));
        assert!(!is_alphanumeric_palindrome("hello"));
        assert!(is_alphanumeric_palindrome(""));
    }

    #[test]
    fn test_find_word_spans() {
        let spans = find_word_spans("  hi  বাংলা ");
        assert_eq!(spans, vec![(2, "hi"), (6, "বাংলা")]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `s.split(' ')` vs `s.split_whitespace()`: `split(' ')` একাধিক space থাকলে খালি slice `""` দেয়,
//    কিন্তু `split_whitespace()` সব whitespace (` `, `\t`, `\n`) collapse করে পরিষ্কার শব্দ দেয়।
// 2. Palindrome বা string matching-এ `Vec<char>` collect না করে `DoubleEndedIterator` (`next()` + `next_back()`)
//    ব্যবহার করলে Extra Space `O(n)` থেকে `O(1)`-এ নেমে আসে—Google interview-এ এটি বড় প্লাস পয়েন্ট!
// 3. `s.bytes()` ব্যবহার করুন যখন আপনি নিশ্চিত যে শুধু ASCII delimiter (যেমন `,`, `:`, `\n`) খুঁজছেন।
