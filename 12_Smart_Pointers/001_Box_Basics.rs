//! # 001: Box<T> Basics (হিপ অ্যালোকেশন ও একক মালিকানা)
//!
//! `Box<T>` হলো Rust-এর সবচেয়ে মৌলিক Smart Pointer, যা ডেটাকে Stack-এর বদলে Heap-এ রাখে।
//! Stack-এ শুধু একটি pointer (সাধারণত 64-bit সিস্টেমে 8 bytes) থাকে, যা Heap memory-কে নির্দেশ করে।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - বড় struct-কে move করার সময় Stack copy কমাতে (শুধু 8-byte pointer move হয়)।
//! - Compile-time-এ যার size অজানা (যেমন Recursive types বা `dyn Trait`) তা handle করতে।
//! - Zero-cost abstraction: Runtime-এ কোনো Reference Counting overhead নেই; `Drop` হলেই Heap memory সাথে সাথে free হয়।
//!
//! ## Complexity:
//! - Allocation / Deallocation: O(1) amortized (system allocator-এর ওপর নির্ভরশীল)।
//! - Dereference (`*`): O(1) — একটি pointer indirection।

use std::mem;

/// একটি বড় ডেটা স্ট্রাকচার যা Stack-এ রাখলে Stack Overflow বা ব্যয়বহুল memcpy হতে পারে।
#[derive(Debug, PartialEq)]
struct LargePayload {
    id: u64,
    buffer: [u8; 1024], // 1 KB ফিক্সড অ্যারে
}

impl LargePayload {
    /// নতুন `LargePayload` তৈরি করে সরাসরি Heap-এ `Box`-এর মধ্যে রাখে।
    fn new_boxed(id: u64, fill_byte: u8) -> Box<Self> {
        // Box::new ডেটাকে Heap-এ allocate করে এবং মালিকানা (Ownership) রিটার্ন করে
        Box::new(Self {
            id,
            buffer: [fill_byte; 1024],
        })
    }
}

/// Box<T> Deref trait implement করে, তাই `&Box<T>` স্বয়ংক্রিয়ভাবে `&T`-তে রূপান্তরিত হয় (Deref Coercion)।
fn inspect_payload(payload: &LargePayload) -> (u64, u8) {
    (payload.id, payload.buffer[0])
}

/// `Box::into_raw` এবং `Box::from_raw` ব্যবহারের উদাহরণ (FFI বা low-level code-এ গুরুত্বপূর্ণ)।
fn roundtrip_raw_pointer(value: i32) -> i32 {
    let boxed = Box::new(value);
    // মালিকানা ত্যাগ করে raw pointer নেওয়া হলো; এখন Drop স্বয়ংক্রিয়ভাবে চলবে না
    let raw_ptr: *mut i32 = Box::into_raw(boxed);

    // SAFETY: `raw_ptr` বৈধ, aligned এবং এই ফাংশনেই `Box::into_raw` থেকে এসেছে।
    unsafe {
        *raw_ptr += 10;
        // পুনরায় Box-এ ফিরিয়ে আনা হলো যাতে scope শেষে memory safely free হয়
        let reclaimed = Box::from_raw(raw_ptr);
        *reclaimed
    }
}

fn main() {
    // ১. সাধারণ primitive value Heap-এ রাখা
    let b = Box::new(42);
    // Deref trait-এর কারণে `*b` দিয়ে ভেতরের মান পড়া যায়
    println!("Box-এর ভেতরের মান: {}, Deref যোগফল: {}", b, *b + 8);

    // ২. Stack vs Heap সাইজ তুলনা
    let boxed_payload = LargePayload::new_boxed(101, 0xAA);
    println!(
        "Stack-এ Box<LargePayload>-এর সাইজ: {} bytes, আসল ডেটার সাইজ: {} bytes",
        mem::size_of_val(&boxed_payload),
        mem::size_of::<LargePayload>()
    );

    // ৩. Deref Coercion: &Box<LargePayload> সরাসরি &LargePayload হিসেবে পাস করা যায়
    let (id, first_byte) = inspect_payload(&boxed_payload);
    println!("Payload ID: {}, First byte: 0x{:X}", id, first_byte);

    // ৪. Ownership Move: Box Copy নয়, Move হয়
    let moved_box = boxed_payload;
    // এখানে `boxed_payload` আর ব্যবহার করা যাবে না (Compile-time Use-After-Move সুরক্ষা)
    println!("Moved payload ID: {}", moved_box.id);

    // ৫. Raw pointer roundtrip
    let updated = roundtrip_raw_pointer(32);
    println!("Raw pointer roundtrip ফলাফল: {}", updated);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_box_deref_and_mutation() {
        let mut num_box = Box::new(10);
        *num_box *= 3;
        assert_eq!(*num_box, 30);
    }

    #[test]
    fn test_stack_size_is_pointer_width() {
        let payload = LargePayload::new_boxed(1, 7);
        assert_eq!(mem::size_of_val(&payload), mem::size_of::<usize>());
        assert_eq!(inspect_payload(&payload), (1, 7));
    }

    #[test]
    fn test_raw_pointer_roundtrip() {
        assert_eq!(roundtrip_raw_pointer(0), 10);
        assert_eq!(roundtrip_raw_pointer(-5), 5);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. প্রশ্ন: `Box<T>` ব্যবহার করলে কি সবসময় পারফরম্যান্স বাড়ে?
//    উত্তর: না! ছোট struct-এর ক্ষেত্রে Stack allocation অনেক দ্রুত (শুধু stack pointer সরানো)।
//    Heap allocation-এ allocator lock ও cache miss হতে পারে। বড় struct move বা dynamic dispatch-এ `Box` ভালো।
// ২. `Box::into_raw` ব্যবহার করার পর যদি `Box::from_raw` কল না করা হয়, তবে Memory Leak হবে।
// ৩. `*b` (dereference) করে non-Copy value বের করলে `Box` থেকে ownership move হয়ে যায় এবং বাকি অংশ deallocate হয়!
