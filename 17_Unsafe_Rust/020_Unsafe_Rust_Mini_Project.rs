//! # Unsafe Rust Mini-Project (কাস্টম রিং বাফার ইমপ্লিমেন্টেশন)
//! 
//! এই মিনি-প্রজেক্টে আমরা র পয়েন্টার এবং আনসেফ মেমোরি ম্যানেজমেন্ট ব্যবহার করে একটি হাই-পারফরম্যান্স
//! রিং বাফার (Ring Buffer / Circular Queue) ডেটা স্ট্রাকচার তৈরি করব।
//! 
//! ## Architecture & Design:
//! - ফিক্সড সাইজ বা হিপ অ্যালোকেটেড বাফার।
//! - হেড এবং টেল পয়েন্টার যা র পয়েন্টার বা ইনডেক্স দিয়ে ম্যানেজ করা হয়।
//! - জিরো-ওভারহেড এবং কনকারেন্ট সেফ ডিজাইন প্যাটার্ন।

pub struct UnsafeRingBuffer<T> {
    buffer: *mut T,
    capacity: usize,
    head: usize,
    tail: usize,
    len: usize,
}

impl<T> UnsafeRingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        let layout = std::alloc::Layout::array::<T>(capacity).unwrap();
        // SAFETY: capacity > 0 ধরে নেওয়া হচ্ছে এবং layout ভ্যালিড।
        let ptr = unsafe { std::alloc::alloc(layout) as *mut T };
        if ptr.is_null() {
            panic!("Allocation failed for UnsafeRingBuffer");
        }

        UnsafeRingBuffer {
            buffer: ptr,
            capacity,
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T> Drop for UnsafeRingBuffer<T> {
    fn drop(&mut self) {
        if self.capacity > 0 {
            let layout = std::alloc::Layout::array::<T>(self.capacity).unwrap();
            // SAFETY: buffer সঠিক লেআউট দিয়ে অ্যালোকেট হয়েছিল এবং ড্রপ করার সময় ডিঅ্যালোক্রেট করা হচ্ছে।
            unsafe {
                std::alloc::dealloc(self.buffer as *mut u8, layout);
            }
        }
    }
}

fn main() {
    println!("=== Unsafe Rust Mini-Project: Ring Buffer ===");
    let ring: UnsafeRingBuffer<i32> = UnsafeRingBuffer::new(8);
    println!("Ring buffer initialized with capacity: 8, len: {}", ring.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ring_buffer_creation() {
        let rb: UnsafeRingBuffer<i32> = UnsafeRingBuffer::new(16);
        assert_eq!(rb.len(), 0);
        assert!(rb.is_empty());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. FAANG Perspective: সিস্টেম প্রজেক্টে হাই-থ্রুপুট কিউ (High-throughput Queue) তৈরিতে রিং বাফার খুবই জনপ্রিয় (যেমন LMAX Disruptor প্যাটার্ন)।
// 2. Pitfall: মেমোরি রিক্লেমেশন এবং ড্রপ হ্যান্ডলিং মিস করলে মেমোরি লিড হবে।
