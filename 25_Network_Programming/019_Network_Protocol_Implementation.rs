//! # 019_Network_Protocol_Implementation: Custom Binary Protocol Implementation (কাস্টম বাইনারি প্রোটোকল)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - ফ্রেম-ভিত্তিক প্রোটোকল (Magic, Length, Type, Payload, Checksum)।
//!
pub struct Frame {
    pub msg_type: u8,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.push(self.msg_type);
        buf.extend_from_slice(&(self.payload.len() as u32).to_be_bytes());
        buf.extend_from_slice(&self.payload);
        buf
    }
}

fn main() {
    let f = Frame { msg_type: 1, payload: b"ping".to_vec() };
    println!("Encoded frame length: {}", f.encode().len());
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Protobuf বা কাস্টম বাইনারি মেসেজিং ইঞ্জিনের মূল ভিত্তি।
