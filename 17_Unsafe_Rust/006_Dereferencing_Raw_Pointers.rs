//! # Dereferencing Raw Pointers (র পয়েন্টার ডি-অ্যারেফারেন্সিং)
//! 
//! এই মডিউলে আমরা র পয়েন্টার ডি-অ্যারেফারেন্স করার সময়কার নিরাপত্তা এবং নিয়মাবলি দেখব।
//! 
//! ## SAFETY Rules for Dereferencing:
//! 1. পয়েন্টারটি অবশ্যই নন-নাল (non-null) হতে হবে।
//! 2. পয়েন্টারটি যে টাইপের দিকে ইশারা করছে, তার প্রপার অ্যালাইনমেন্ট থাকতে হবে।
//! 3. পয়েন্টারটি যে মেমোরি রেঞ্জ পয়েন্ট করছে তা অবশ্যই ভ্যালিড এবং ইনিশিয়ালাইজড হতে হবে।
//! 4. অ্যালিয়াশিং রুলস (Aliasing rules): মিউটেবল পয়েন্টারের ক্ষেত্রে একই সময়ে অন্য কোনো পয়েন্টার বা রেফারেন্স দিয়ে ওই মেমোরি এক্সেস করা যাবে না।

/// নিরাপদ উপায়ে র পয়েন্টার ডি-অ্যারেফারেন্স করার ফাংশন।
fn safe_dereference(ptr: *const i32) -> Option<i32> {
    if ptr.is_null() {
        None
    } else {
        // SAFETY: ptr চেক করা হয়েছে যে এটি নাল নয়, এবং ধরে নেওয়া হচ্ছে এটি ভ্যালিড মেমোরি পয়েন্ট করছে।
        Some(unsafe { *ptr })
    }
}

fn main() {
    println!("=== Dereferencing Raw Pointers Demo ===");
    let x = 99;
    let res = safe_dereference(&x as *const i32);
    println!("Dereferenced value: {:?}", res);

    let null_res = safe_dereference(std::ptr::null());
    println!("Null dereferenced value: {:?}", null_res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_deref() {
        let val = 77;
        assert_eq!(safe_dereference(&val), Some(77));
        assert_eq!(safe_dereference(std::ptr::null()), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: স্ট্যাক বা হিপ থেকে মেমোরি ফ্রি (Drop) হওয়ার পর সেই পয়েন্টার ডি-অ্যারেফারেন্স করা (Use-After-Free).
// 2. Interview Q: "What happens if you dereference a dangling raw pointer?"
//    Ans: Segmentation fault অথবা সাইলেন্ট মেমোরি করাপশন (Undefined Behavior).
