//! # 001: Rust Memory Model (রাস্ট মেমরি মডেল: Ownership, Lifetimes ও Aliasing Rules)
//!
//! Rust-এ কোনো Garbage Collector (GC) নেই, আবার C/C++-এর মতো manual `free()`-ও সাধারণত লিখতে হয় না।
//! বরং Rust-এর Memory Model তিনটি স্তম্ভের ওপর দাঁড়িয়ে আছে:
//! ১. **Ownership**: প্রতিটি মানের (value) একজন একক মালিক (owner) থাকে।
//! ২. **Aliasing XOR Mutability**: একটি ডেটার জন্য একই সময়ে হয় অসংখ্য Immutable (`&T`) রেফারেন্স থাকবে,
//!    নয়তো কেবল একটি Mutable (`&mut T`) রেফারেন্স থাকবে—কিন্তু কখনোই উভয়টি একসাথে নয়!
//! ৩. **Deterministic Destruction (RAII)**: মালিক scope-এর বাইরে গেলে সাথে সাথে memory মুক্ত হয়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Zero GC pauses (Low tail-latency, P99 < 1ms সিস্টেম যেমন Database, Proxy, Game Engine)।
//! - Compile-time-এ Data Race, Use-After-Free, এবং Double-Free নির্মূল।

use std::mem;

#[derive(Debug)]
struct Buffer {
    name: String,
    data: Vec<u8>,
}

/// ডেটাকে Move না করে কেবল Read-only Borrow (`&Buffer`) নেয়।
fn checksum(buf: &Buffer) -> u32 {
    buf.data.iter().map(|&b| b as u32).sum()
}

/// Exclusive Mutable Borrow (`&mut Buffer`) নিয়ে ইন-প্লেস পরিবর্তন করে।
fn append_byte(buf: &mut Buffer, byte: u8) {
    buf.data.push(byte);
}

/// Ownership গ্রহণ করে ও কাজ শেষে মেমরি মুক্ত করে (Move semantics)।
fn consume_buffer(buf: Buffer) -> usize {
    let len = buf.data.len();
    println!("Buffer '{}' consume ও drop হচ্ছে (size={} bytes)", buf.name, len);
    len
} // এখানে `buf` এবং এর ভেতরের `String` ও `Vec`-এর Heap মেমরি নির্ধারিত সময়ে মুক্ত হয়

fn main() {
    // ১. Static/Read-only Data Segment-এ থাকা string literal
    let static_tag: &'static str = "prod-cluster-v1";
    println!("Static tag address: {:p}", static_tag.as_ptr());

    // ২. Stack-এ `Buffer` struct, কিন্তু ভেতরের `name` ও `data` Heap-এ
    let mut buf = Buffer {
        name: String::from(static_tag),
        data: vec![10, 20, 30],
    };

    // Non-Lexical Lifetimes (NLL): r1 ও r2 শেষবার ব্যবহারের পরই তাদের lifetime শেষ!
    let r1 = &buf;
    let r2 = &buf;
    println!("দুটি shared borrow -> checksum: {}, name: {}", checksum(r1), r2.name);
    // এখানে r1 ও r2 আর ব্যবহৃত হয়নি, তাই এখনই mutable borrow নেওয়া বৈধ!

    append_byte(&mut buf, 40);
    println!("append_byte পর checksum: {}", checksum(&buf));

    // ৩. Stack সাইজ বনাম Heap ডেটা
    println!(
        "Stack-এ Buffer struct-এর সাইজ: {} bytes",
        mem::size_of::<Buffer>()
    );

    // ৪. Ownership Move
    let total = consume_buffer(buf);
    println!("মোট বাইট প্রসেসড: {}", total);
    // `buf` এখন moved; নিচের লাইনটি ব্যবহার করলে Compile-time Use-After-Move error হতো।
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nll_allows_sequential_shared_then_mutable_borrow() {
        let mut buf = Buffer {
            name: "test".into(),
            data: vec![1, 2, 3],
        };
        let sum_before = checksum(&buf);
        assert_eq!(sum_before, 6);

        append_byte(&mut buf, 4);
        assert_eq!(checksum(&buf), 10);
    }

    #[test]
    fn test_move_transfers_ownership() {
        let buf = Buffer {
            name: "owned".into(),
            data: vec![5, 5],
        };
        assert_eq!(consume_buffer(buf), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এর Memory Model কেন LLVM-এর সাথে মিলে দুর্দান্ত অপ্টিমাইজেশন দেয়?
//    কারণ `&mut T` মানে গ্যারান্টিড `noalias`—অন্য কোনো pointer ওই মেমরিতে লিখছে বা পড়ছে না,
//    ফলে কম্পাইলার নির্ভয়ে vectorization ও register caching করতে পারে!
// ২. Value যখন Move হয়, তখন Rust কেবল একটি shallow bitwise copy (`memcpy`) করে (Stack-এর bytes কপি হয়)
//    এবং পুরনো ভেরিয়েবলকে compile-time-এ invalid করে দেয়—Heap-এ কোনো কপি হয় না!
// ৩. Uninitialized memory পড়া Rust-এ compile-time-এ নিষিদ্ধ (যদি না `MaybeUninit<T>` unsafe ব্যবহার হয়)।
