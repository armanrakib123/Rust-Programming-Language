//! # 010: Binary File Processing (বাইনারি ফাইল প্রসেসিং)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - নেটওয়ার্ক প্যাকেট, ইমেজ ফাইল, ডেটাবেস WAL (Write-Ahead Log), এবং কাস্টম প্রোটোকল
//!   পার্সিংয়ের জন্য বাইনারি ডেটা (`u8` বাইটস) সরাসরি রিড/রাইট করা অপরিহার্য।
//! - Little-Endian vs Big-Endian হ্যান্ডলিং সিস্টেম প্রোগ্রামিং ইন্টারভিউয়ের একটি কমন টপিক।

use std::fs::File;
use std::io::{self, Read, Write, Seek, SeekFrom};

/// একটি সরল বাইনারি রেকর্ড (হেডার + পেলোড)
pub struct BinaryRecord {
    pub magic: [u8; 4], // ফাইল সিগনেচার "RUST"
    pub version: u16,   // প্রোটোকল ভার্সন (u16 little-endian)
    pub payload_len: u32,
    pub payload: Vec<u8>,
}

impl BinaryRecord {
    pub fn new(version: u16, payload: Vec<u8>) -> Self {
        Self {
            magic: *b"RUST",
            version,
            payload_len: payload.len() as u32,
            payload,
        }
    }

    /// বাইনারি স্ট্রিম-এ রেকর্ডটি রাইট করা
    pub fn write_to<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        writer.write_all(&self.magic)?;
        writer.write_all(&self.version.to_le_bytes())?;
        writer.write_all(&self.payload_len.to_le_bytes())?;
        writer.write_all(&self.payload)?;
        Ok(())
    }

    /// বাইনারি স্ট্রিম থেকে রেকর্ড ডিকোড করা
    pub fn read_from<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut magic = [0u8; 4];
        reader.read_exact(&mut magic)?;
        if &magic != b"RUST" {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid magic bytes"));
        }

        let mut v_buf = [0u8; 2];
        reader.read_exact(&mut v_buf)?;
        let version = u16::from_le_bytes(v_buf);

        let mut len_buf = [0u8; 4];
        reader.read_exact(&mut len_buf)?;
        let payload_len = u32::from_le_bytes(len_buf);

        let mut payload = vec![0u8; payload_len as usize];
        reader.read_exact(&mut payload)?;

        Ok(Self { magic, version, payload_len, payload })
    }
}

fn main() -> io::Result<()> {
    let temp_path = std::env::temp_dir().join("test_binary_record.bin");
    
    // 1. Write binary record
    let record = BinaryRecord::new(1, b"Hello FAANG Systems".to_vec());
    {
        let mut file = File::create(&temp_path)?;
        record.write_to(&mut file)?;
    }

    // 2. Read binary record back
    {
        let mut file = File::open(&temp_path)?;
        let decoded = BinaryRecord::read_from(&mut file)?;
        println!("Decoded Version: {}", decoded.version);
        println!("Decoded Payload: {}", String::from_utf8_lossy(&decoded.payload));
    }

    // Clean up
    let _ = std::fs::remove_file(temp_path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_roundtrip() {
        let original = BinaryRecord::new(2, b"Test data".to_vec());
        let mut buffer = Vec::new();
        original.write_to(&mut buffer).unwrap();

        let mut cursor = io::Cursor::new(buffer);
        let decoded = BinaryRecord::read_from(&mut cursor).unwrap();
        assert_eq!(decoded.magic, *b"RUST");
        assert_eq!(decoded.version, 2);
        assert_eq!(decoded.payload, b"Test data");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Endianness Matters: নেটওয়ার্কে সবসময় Network Byte Order (Big-Endian) ব্যবহৃত হয়,
//    কিন্তু x86/ARM সিপিইউ সাধারণত Little-Endian। তাই `.to_be_bytes()` বা `.to_le_bytes()` এক্সপ্লিসিটলি উল্লেখ করুন।
// 2. Security: `payload_len` পড়ার সময় কখনোই আনচেকড মেমোরি এলোকেট করবেন না (যেমন `vec![0; 4GB]` এলোকেশন চেষ্টা করলে OOM হতে পারে)।
