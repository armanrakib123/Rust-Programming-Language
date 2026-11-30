//! # Associated Constants (অ্যাসোসিয়েটেড কনস্ট্যান্টস)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Compile-time configuration ও type-level metadata প্রকাশ করার জন্য Associated Constants
//!   অত্যন্ত কার্যকর (Zero-cost abstraction)।
//! - Embedded systems, protocol parsers, database drivers এবং cryptography libraries-এ
//!   প্রতিটি implementation-এর নিজস্ব fixed limit, version, বা magic number নির্ধারণ করতে ব্যবহৃত হয়।
//!
//! Core Concepts:
//! - Trait-এর ভেতর `const NAME: Type;` ডিক্লেয়ার করা হয় এবং optional default value-ও দেওয়া যায়।
//! - Associated Type-এর মতোই এটি implementation-specific, কোনো runtime overhead নেই।
//! - Const generics বা `const fn`-এর সাথে মিলিয়ে compile-time validation সম্ভব।
//!
//! Time & Space Complexity:
//! - Compile-time resolution: Runtime-এ `O(1)` এবং zero heap allocation।

/// নেটওয়ার্ক প্রোটোকল বা প্যাকেট প্রসেসরের জন্য একটি Trait,
/// যেখানে প্রতিটি প্রোটোকলের নিজস্ব constant metadata থাকবে।
pub trait PacketProtocol {
    /// প্রোটোকলের নাম (static string slice, binary-এর data segment-এ থাকে)
    const PROTOCOL_NAME: &'static str;

    /// সর্বোচ্চ অনুমোদিত payload size (bytes-এ)
    const MAX_PAYLOAD_BYTES: usize;

    /// ডিফল্ট header size; চাইলে implementor এটি override করতে পারবে
    const HEADER_SIZE: usize = 8;

    /// একটি প্যাকেট বৈধ কি না তা compile-time constant ব্যবহার করে যাচাই করে
    fn is_valid_payload(&self, payload_len: usize) -> bool {
        payload_len > 0 && payload_len <= Self::MAX_PAYLOAD_BYTES
    }

    /// মোট প্যাকেট সাইজ হিসাব করে
    fn total_frame_size(&self, payload_len: usize) -> Option<usize> {
        if self.is_valid_payload(payload_len) {
            // Checked addition overflow এড়াতে সাহায্য করে (Production safety)
            Self::HEADER_SIZE.checked_add(payload_len)
        } else {
            None
        }
    }
}

/// HTTP/2-এর জন্য একটি lightweight protocol marker struct (Zero-Sized Type / ZST)
pub struct Http2Protocol;

impl PacketProtocol for Http2Protocol {
    const PROTOCOL_NAME: &'static str = "HTTP/2";
    const MAX_PAYLOAD_BYTES: usize = 16_384; // 16 KB default frame limit
    const HEADER_SIZE: usize = 9; // HTTP/2 frame header 9 bytes
}

/// Custom IoT binary protocol, যা default HEADER_SIZE (8 bytes) ব্যবহার করবে
pub struct IotSensorProtocol;

impl PacketProtocol for IotSensorProtocol {
    const PROTOCOL_NAME: &'static str = "IoT-Bin-v1";
    const MAX_PAYLOAD_BYTES: usize = 256;
    // HEADER_SIZE এখানে override করা হয়নি, তাই default 8 ব্যবহৃত হবে
}

/// Generic ফাংশন যা যেকোনো `PacketProtocol` implementation-এর constant অ্যাক্সেস করতে পারে।
/// Monomorphization-এর কারণে compile time-এ প্রতিটি type-এর জন্য আলাদা optimized code তৈরি হয়।
pub fn inspect_protocol<P: PacketProtocol>(protocol: &P, sample_payload: usize) -> String {
    let status = match protocol.total_frame_size(sample_payload) {
        Some(total) => format!("Valid (Total Frame: {} bytes)", total),
        None => String::from("Invalid payload size"),
    };
    format!(
        "[{}] Header: {}B, Max Payload: {}B -> {}",
        P::PROTOCOL_NAME,
        P::HEADER_SIZE,
        P::MAX_PAYLOAD_BYTES,
        status
    )
}

fn main() {
    let http2 = Http2Protocol;
    let iot = IotSensorProtocol;

    println!("{}", inspect_protocol(&http2, 1024));
    println!("{}", inspect_protocol(&iot, 512)); // IoT-এর max 256, তাই Invalid দেখাবে

    // সরাসরি Type-এর মাধ্যমে Associated Constant অ্যাক্সেস করা যায়
    println!("HTTP/2 Max Payload = {}", Http2Protocol::MAX_PAYLOAD_BYTES);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_constants_and_defaults() {
        assert_eq!(Http2Protocol::PROTOCOL_NAME, "HTTP/2");
        assert_eq!(Http2Protocol::HEADER_SIZE, 9);
        assert_eq!(IotSensorProtocol::HEADER_SIZE, 8);
    }

    #[test]
    fn test_valid_and_boundary_payloads() {
        let iot = IotSensorProtocol;
        assert!(!iot.is_valid_payload(0)); // Edge case: 0 byte payload invalid
        assert!(iot.is_valid_payload(256)); // Exact boundary
        assert!(!iot.is_valid_payload(257)); // Over limit
        assert_eq!(iot.total_frame_size(256), Some(264));
        assert_eq!(iot.total_frame_size(0), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Associated Constant বনাম Struct Field: প্রতিটি instance-এ যদি value আলাদা না হয়,
//    তবে Associated Constant ব্যবহার করুন; এতে struct-এর memory footprint (Stack/Heap) শূন্য থাকে।
// 2. Object Safety Pitfall: যেসব Trait-এ Associated Constant থাকে, সেগুলো `dyn Trait` (Trait Object)
//    হিসেবে ব্যবহার করা যায় না, কারণ vtable-এ constant-এর জন্য generic dispatch থাকে না।
// 3. Const Generics-এর সাথে সংযোগ: Rust-এ `[u8; P::HEADER_SIZE]`-এর মতো syntax সরাসরি stable-এ
//    কিছু সীমাবদ্ধতার মুখে পড়ে (`generic_const_exprs`), তাই ইন্টারভিউয়ে এই limitation জানা প্লাস পয়েন্ট।
