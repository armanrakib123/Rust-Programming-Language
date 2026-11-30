//! # Fuzz Testing Concepts & Cargo-Fuzz
//! 
//! এই মডিউলে ফাজ টেস্টিং (Fuzz Testing) এবং আনস্ট্রাকচারড বাইনারি ইনপুট পার্সিং টেস্ট করার কৌশল আলোচনা করা হয়েছে।
//!
//! ## Cargo / CLI Commands:
//! - `cargo install cargo-fuzz`
//! - `cargo fuzz init`
//! - `cargo fuzz run fuzz_target_1`
//!
//! ## Core Concepts:
//! 1. **Coverage-guided Fuzzing**: লিফটম বা আহাব ফাজারের মতো টুল কোড কভারেজ ট্র্যাক করে নতুন ইনপুট জেনারেট করে।
//! 2. **Security Vulnerabilities**: বাফার ওভারফ্লো, মেমোরি করাপশন বা আনহ্যান্ডলড এরর খুঁজে বের করতে অত্যন্ত কার্যকরী।

pub fn parse_packet(data: &[u8]) -> Result<u32, &'static str> {
    if data.len() < 4 {
        return Err("Packet too short");
    }
    // প্রথম ৪ বাইটকে ইউথ্রিটু (u32) হিসেবে পার্স করা
    let val = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if val == 42000 {
        return Err("Magic number restricted");
    }
    Ok(val)
}

fn main() {
    println!("=== Fuzz Testing Concepts Demo ===");
    let dummy_packet = &[1, 2, 3, 4, 5];
    match parse_packet(dummy_packet) {
        Ok(v) => println!("Parsed packet value: {}", v),
        Err(e) => println!("Parse error: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_packet_edge_cases() {
        // ছোট বাউন্ডারি টেস্ট
        assert!(parse_packet(&[1, 2]).is_err());
        assert!(parse_packet(&[1, 2, 3, 4]).is_ok());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Memory Safety in C vs Rust**: Rust-এ মেমোরি সেফটি গ্যারান্টি থাকলেও লজিক বাগ বা ইনফিনিট লুপ ফাজিংয়ের মাধ্যমে নিখুঁতভাবে ধরা পড়ে।
// 2. **Continuous Fuzzing**: প্রোডাকশন রেডি সিস্টেমে সিআই/সিডি পাইপলাইনে ফাজ টেস্টিং নিয়মিত চালানো উচিত।
