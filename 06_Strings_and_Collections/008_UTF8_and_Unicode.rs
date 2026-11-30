//! # 008: UTF-8 এবং Unicode Deep Dive
//!
//! এই ফাইলে UTF-8 encoding, Unicode Scalar Value (`char`), Bytes বনাম Code Points বনাম Grapheme Clusters ব্যাখ্যা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Internationalization (i18n), Text Editor, Search Engine ও Tokenizer তৈরিতে UTF-8 বোঝা অপরিহার্য।
//! - Rust-এর `String` এবং `&str` ভাষাগতভাবেই **guaranteed valid UTF-8**।
//!
//! ## Core Concepts:
//! - **Bytes (`u8`)**: Memory-তে আসল raw bytes (1..4 bytes per scalar)।
//! - **Unicode Scalar Value (`char`)**: Rust-এ প্রতি `char` সর্বদা **4 bytes** (UTF-32 code point, surrogate বাদে)।
//! - **Grapheme Cluster**: মানুষের চোখে একটি অক্ষর (যেমন বাংলা যুক্তাক্ষর 'ক্ষ' = ক + ্ + ষ = ৩টি `char`!)।

/// একটি String-এর byte, Unicode scalar (`char`) ও UTF-16 code unit সংখ্যা বিশ্লেষণ করে
pub fn inspect_unicode(text: &str) {
    println!("Text: \"{}\"", text);
    println!("  Bytes (len)       : {}", text.len());
    println!("  Unicode chars     : {}", text.chars().count());
    println!("  UTF-16 units      : {}", text.encode_utf16().count());
    println!("  ASCII only?       : {}", text.is_ascii());
}

/// ASCII String-কে reverse করা (O(n)) বনাম Unicode-aware char reverse
pub fn reverse_chars(text: &str) -> String {
    // সতর্কতা: এটি char-by-char reverse করে; combining diacritics/যুক্তাক্ষরের জন্য grapheme crate লাগে।
    text.chars().rev().collect()
}

/// প্রথম invalid UTF-8 byte-এর অবস্থান খুঁজে বের করে (std::str::from_utf8 ব্যবহার করে)
pub fn validate_utf8_offset(data: &[u8]) -> Result<&str, usize> {
    match std::str::from_utf8(data) {
        Ok(valid_str) => Ok(valid_str),
        Err(err) => Err(err.valid_up_to()),
    }
}

fn main() {
    // ১. ASCII vs বাংলা vs Emoji
    inspect_unicode("Rust");       // 4 bytes, 4 chars
    inspect_unicode("বাংলা");      // 15 bytes (5 chars * 3 bytes), 5 chars
    inspect_unicode("ক্ষ");        // 9 bytes, 3 chars ('ক', '্', 'ষ') -> ১টি grapheme!
    inspect_unicode("👨‍👩‍👧");       // 18 bytes, 5 chars (3 emojis + 2 ZWJ) -> ১টি grapheme!

    // ২. `char` size সবসময় 4 bytes
    println!("\nSize of Rust `char`: {} bytes", std::mem::size_of::<char>());

    // ৩. Byte-level representation দেখা
    let s = "অ";
    println!("'অ' UTF-8 bytes: {:02X?}", s.as_bytes()); // [E0, A6, 85]

    // ৪. Reverse করা
    println!("Reverse 'Rust': {}", reverse_chars("Rust"));

    // ৫. Stream বা buffer থেকে UTF-8 validation
    let stream = [b'O', b'K', 0xE0, 0xA6]; // অসম্পূর্ণ বাংলা UTF-8 sequence
    match validate_utf8_offset(&stream) {
        Ok(text) => println!("Valid: {}", text),
        Err(valid_len) => println!("Valid up to byte index: {}", valid_len),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_vs_byte_counts() {
        let bangla = "কখ";
        assert_eq!(bangla.len(), 6); // প্রতিটি ৩ byte
        assert_eq!(bangla.chars().count(), 2);
    }

    #[test]
    fn test_utf8_validation_offset() {
        let partial = [b'A', b'B', 0xFF];
        assert_eq!(validate_utf8_offset(&partial), Err(2));
        assert_eq!(validate_utf8_offset(b"ABC"), Ok("ABC"));
    }

    #[test]
    fn test_reverse_chars() {
        assert_eq!(reverse_chars("abc🦀"), "🦀cba");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `s.chars().count()` হলো `O(n)` operation (কারণ UTF-8 decode করে গুনতে হয়), যেখানে `s.len()` হলো `O(1)`!
// 2. বাংলা যুক্তাক্ষর বা emoji-তে একাধিক `char` থাকে; তাই UI-তে cursor movement বা text truncation
//    করার সময় Production-এ `unicode-segmentation` crate-এর `graphemes()` ব্যবহার করা হয়।
// 3. `char` UTF-8 নয়—Rust-এ `char` মানে 4-byte Unicode Scalar Value (`U+0000..=U+D7FF`, `U+E000..=U+10FFFF`)।
