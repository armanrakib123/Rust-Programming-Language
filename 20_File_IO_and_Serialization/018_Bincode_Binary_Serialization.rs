//! # 018: Bincode Binary Serialization (বিনকোড কম্প্যাক্ট সিরিয়ালাইজেশন)
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! bincode = "1.3"
//! serde = { version = "1.0", features = ["derive"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - JSON বা XML-এর তুলনায় বাইনারি ফরম্যাট (Bincode) ৫ থেকে ১০ গুণ ছোট এবং ডজন খানেক গুণ দ্রুত পার্স হয়।
//! - হাই-পারফরম্যান্স ইন্টার-প্রসেস কমিউনিকেশন (IPC), ইন-মেমরি ক্যাশ এবং ডিস্ট্রিবিউটেড মেসেজিংয়ে Bincode বহুল ব্যবহৃত।

use std::convert::TryInto;

#[derive(Debug, PartialEq)]
pub struct CompactTelemetry {
    pub sensor_id: u32,
    pub timestamp_sec: u64,
    pub temperature: f32,
}

impl CompactTelemetry {
    /// Zero-dependency compact binary serializer (Bincode-এর কর্মপদ্ধতি)
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(16);
        buf.extend_from_slice(&self.sensor_id.to_le_bytes());
        buf.extend_from_slice(&self.timestamp_sec.to_le_bytes());
        buf.extend_from_slice(&self.temperature.to_le_bytes());
        buf
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 16 { return None; }
        let sensor_id = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
        let timestamp_sec = u64::from_le_bytes(bytes[4..12].try_into().ok()?);
        let temperature = f32::from_le_bytes(bytes[12..16].try_into().ok()?);
        Some(Self { sensor_id, timestamp_sec, temperature })
    }
}

fn main() {
    let t = CompactTelemetry { sensor_id: 101, timestamp_sec: 1700000000, temperature: 28.5 };
    let bin = t.encode();
    println!("Serialized byte length: {} bytes (vs ~60 bytes in JSON!)", bin.len());
    let decoded = CompactTelemetry::decode(&bin).unwrap();
    println!("Decoded Telemetry: {:?}", decoded);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compact_encoding() {
        let orig = CompactTelemetry { sensor_id: 42, timestamp_sec: 1234567, temperature: -5.25 };
        let bytes = orig.encode();
        assert_eq!(CompactTelemetry::decode(&bytes), Some(orig));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Schema Evolution: Bincode কোনো ফিল্ড নেম স্টোর করে না, তাই ডেটা মডেল পরিবর্তন করলে
//    পুরনো বাইনারি ডেটা ভেঙে যায়। লং-টার্ম স্টোরেজের জন্য Protobuf/FlatBuffers বা Avro ভালো।
