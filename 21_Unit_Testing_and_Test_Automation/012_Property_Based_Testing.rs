//! # Property-Based Testing Concepts
//! 
//! এই মডিউলে প্রপার্টি বেসড টেস্টের মূল তত্ত্ব এবং হ্যান্ডমেড প্রপার্টি ইনভ্যারিয়েন্ট ভ্যালিডেশন দেখানো হয়েছে।
//!
//! ## Core Concepts:
//! 1. **Example-based vs Property-based**: নির্দিষ্ট কিছু উদাহরণের পরিবর্তে ইনপুট ডোমেইনের র্যান্ডম প্রপার্টি (যেমন: `rev(rev(s)) == s`) যাচাই করা।
//! 2. **Invariants**: কোডের এমন কিছু শর্ত যা সব ইনপুটের জন্যই সত্য হওয়া উচিত।

pub fn reverse_vector<T: Clone>(v: &[T]) -> Vec<T> {
    let mut rev = v.to_vec();
    rev.reverse();
    rev
}

fn main() {
    println!("=== Property-Based Testing Concepts Demo ===");
    let original = vec![1, 2, 3, 4, 5];
    let twice_reversed = reverse_vector(&reverse_vector(&original));
    println!("Property holds: {:?}", original == twice_reversed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse_property_manual_fuzzing() {
        // প্রপার্টি: কোনো ভেক্টরকে দুবার রিভার্স করলে আগের ভেক্টর ফিরে আসতেই হবে
        for len in 0..50 {
            let vec: Vec<i32> = (0..len).collect();
            let rev1 = reverse_vector(&vec);
            let rev2 = reverse_vector(&rev1);
            assert_eq!(vec, rev2, "Failed for vector of length {}", len);
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Edge Case Discovery**: প্রপার্টি বেসড টেস্ট মানুষের চিন্তার বাইরে গিয়ে এমন সব এজ কেস বা ইনপুট খুঁজে বের করে যা সিস্টেম ক্র্যাশ করাতে পারে।
// 2. **Shrinking**: `proptest` বা এ জাতীয় লাইব্রেরি ফেল করার পর সবচেয়ে ছোট ইনপুটটি খুঁজে বের করে (Shrinking) ডিবাগিং সহজ করে।
