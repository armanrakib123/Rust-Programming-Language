//! # Trait Definitions - সমৃদ্ধ ট্রেইট ডিজাইন: Methods, Associated Constants ও Supertraits
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! একটি ভালো Trait Definition কেবল ফাংশন সিগনেচারের তালিকা নয়; এতে **Associated Constants**,
//! **Supertraits** (যেমন `trait Comparable: PartialEq + Debug`), এবং স্পষ্ট মেথড রিসিভার
//! (`&self`, `&mut self`, `self`) থাকে। স্ট্যান্ডার্ড লাইব্রেরির `Iterator`, `Error`, বা `Copy`
//! ট্রেইটগুলো এভাবেই ডিজাইন করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **Supertrait (`trait A: B`)**: যদি কোনো টাইপ `A` ইমপ্লিমেন্ট করতে চায়, তবে তাকে অবশ্যই
//!    আগে `B` ইমপ্লিমেন্ট করতে হবে।
//! 2. **Associated Constants**: ট্রেইটের সাথে যুক্ত ধ্রুবক মান (যেমন `const MAX_PACKET_SIZE: usize`)।
//! 3. **Marker Traits**: কোনো মেথড নেই, কেবল কম্পাইল-টাইম প্রোপার্টি প্রকাশ করে (যেমন `Send`, `Sync`, `Copy`)।

use std::fmt;

/// একটি Marker Trait: বোঝায় যে প্রোটোকল পেলোডটি অডিট লগিংয়ের জন্য নিরাপদ (কোনো গোপন পাসওয়ার্ড নেই)।
pub trait AuditSafe {}

/// Supertrait (`fmt::Debug + AuditSafe`) ও Associated Constant-সহ একটি প্রোটোকল ট্রেইট।
pub trait PacketSerializable: fmt::Debug + AuditSafe {
    /// প্রতিটি প্রোটোকলের সর্বোচ্চ অনুমোদিত বাইট সাইজ (Associated Constant)
    const PROTOCOL_VERSION: u8;
    const MAX_BYTES: usize = 1024; // ডিফল্ট কনস্ট্যান্ট মান

    /// সিরিয়ালাইজেশন মেথড (`&self` ধার করে)
    fn encode(&self) -> Vec<u8>;

    /// স্টেট পরিবর্তনের মেথড (`&mut self` ধার করে)
    fn reset(&mut self);

    /// ডিফল্ট ভ্যালিডেশন মেথড যা Associated Constant ব্যবহার করে
    fn validate_size(&self) -> bool {
        self.encode().len() <= Self::MAX_BYTES
    }
}

#[derive(Debug, PartialEq)]
struct TelemetryPacket {
    sensor_id: u32,
    reading: i32,
}

// মার্কার ট্রেইট ইমপ্লিমেন্টেশন (কোনো বডি নেই)
impl AuditSafe for TelemetryPacket {}

impl PacketSerializable for TelemetryPacket {
    const PROTOCOL_VERSION: u8 = 2;
    const MAX_BYTES: usize = 16; // ট্রেইটের ডিফল্ট 1024 ওভাররাইড করা হলো

    fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(9);
        buf.push(Self::PROTOCOL_VERSION);
        buf.extend_from_slice(&self.sensor_id.to_le_bytes());
        buf.extend_from_slice(&self.reading.to_le_bytes());
        buf
    }

    fn reset(&mut self) {
        self.reading = 0;
    }
}

fn inspect_and_encode<P: PacketSerializable>(packet: &P) -> Vec<u8> {
    println!(
        "প্যাকেট (v{}): {:?}, সাইজ বৈধ? {}",
        P::PROTOCOL_VERSION,
        packet, // fmt::Debug Supertrait-এর কারণে এটি সম্ভব!
        packet.validate_size()
    );
    packet.encode()
}

fn main() {
    println!("=== Trait Definitions (Supertraits & Constants) ডেমো ===");

    let mut pkt = TelemetryPacket {
        sensor_id: 101,
        reading: 275,
    };

    let bytes = inspect_and_encode(&pkt);
    println!("এনকোডেড বাইটস ({} bytes): {:?}", bytes.len(), bytes);

    pkt.reset();
    println!("রিসেট করার পর: {:?}", pkt);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_encoding_and_constants() {
        let mut pkt = TelemetryPacket {
            sensor_id: 1,
            reading: 42,
        };
        let encoded = pkt.encode();
        assert_eq!(encoded.len(), 9);
        assert_eq!(encoded[0], TelemetryPacket::PROTOCOL_VERSION);
        assert!(pkt.validate_size());

        pkt.reset();
        assert_eq!(pkt.reading, 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. **Supertrait vs Inheritance**: `trait Child: Parent` মানে OOP-এর ইনহেরিট্যান্স নয়! এর অর্থ
//    হলো `Self: Parent` একটি Trait Bound মাত্র—`Child` ইমপ্লিমেন্ট করতে হলে `Parent`-ও থাকতে হবে।
// ২. Associated Constant থাকা সত্ত্বেও যদি কনস্ট্যান্ট `Self`-এর ওপর নির্ভর না করে, তবুও সাধারণত
//    Associated Constant বা Generic Method থাকলে Trait-টি Object-Safe (`dyn Trait`) থাকে না!
// ৩. Marker Trait (`Send`, `Sync`, `AuditSafe`) কম্পাইল-টাইমে **Zero Runtime Cost**-এ
//    সেমান্টিক ইনভ্যারিয়েন্ট এনফোর্স করতে অসাধারণ।
