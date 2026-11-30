//! # Unsafe Abstraction Design (আনসেফ অ্যাবস্ট্রাকশন ডিজাইন প্যাটার্ন)
//! 
//! এই মডিউলে আমরা দেখব কীভাবে ইন্টারনাল আনসেফ কোডকে সেফ এপিআই-এর ভেতরে র‍্যাপ করে একটি কাস্টম ডেটা স্ট্রাকচার (যেমন সিম্পল ভেক্টর) তৈরি করা যায়।
//! 
//! ## FAANG Engineering Best Practice:
//! গুগলে সিস্টেম লেভেল লাইব্রেরি লেখার সময় এই ডিজাইন প্যাটার্নটি বহুল ব্যবহৃত হয়। বাইরের দুনিয়ার জন্য এপিআই ১০০% সেফ,
//! কিন্তু ভেতরে র মেমোরি ম্যানিপুলেশন করা হয়।

pub struct SimpleVector<T> {
    ptr: *mut T,
    cap: usize,
    len: usize,
}

impl<T> SimpleVector<T> {
    pub fn new() -> Self {
        SimpleVector {
            ptr: std::ptr::null_mut(),
            cap: 0,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl<T> Drop for SimpleVector<T> {
    fn drop(&mut self) {
        if self.cap > 0 {
            // Cleanup logic (simplified)
            println!("Dropping SimpleVector, capacity: {}", self.cap);
        }
    }
}

fn main() {
    println!("=== Unsafe Abstraction Design Demo ===");
    let vec: SimpleVector<i32> = SimpleVector::new();
    println!("SimpleVector created with len: {}", vec.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_vector() {
        let v: SimpleVector<i32> = SimpleVector::new();
        assert_eq!(v.len(), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rule: "Safe Rust on the outside, Unsafe Rust on the inside."
// 2. Interview Q: "What responsibility does the author of an unsafe abstraction have?"
//    Ans: লেখককে নিশ্চিত করতে হবে যে কোনো অবস্থাতেই ক্লায়েন্ট কোড সেফ ইন্টারফেস ব্যবহার করে মেমোরি করাপশন বা UB ঘটাতে পারবে না।
