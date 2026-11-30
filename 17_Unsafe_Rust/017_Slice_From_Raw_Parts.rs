//! # Slice From Raw Parts (র পার্টস থেকে স্লাইস তৈরি)
//! 
//! এই মডিউলে আমরা `std::slice::from_raw_parts` এবং `from_raw_parts_mut` ব্যবহার করে র পয়েন্টার থেকে রাস্ট স্লাইস (`&[T]`) তৈরি করা শিখব।
//! 
//! ## SAFETY Invariants:
//! 1. `ptr` অবশ্যই অন্তত `len * size_of::<T>()` বাইট পর্যন্ত ভ্যালিড মেমোরি পয়েন্ট করতে হবে।
//! 2. পয়েন্টারটি প্রপারলি অ্যালাইনড হতে হবে।
//! 3. পয়েন্টারটি লাইভ এবং ইনিশিয়ালাইজড ডেটা পয়েন্ট করতে হবে।
//! 4. স্লাইসের লাইফটাইমের মধ্যে ডেটা মিউটেট হলে বোরো রুলস মেনে চলতে হবে।

fn slice_from_raw_demo() {
    let numbers: [i32; 4] = [10, 20, 30, 40];
    let ptr = numbers.as_ptr();
    let len = numbers.len();

    // SAFETY: ptr numbers অ্যারের স্টার্ট পয়েন্ট করছে এবং len হলো এর সঠিক লেন্থ। মেমোরি ভ্যালিড।
    let slice: &[i32] = unsafe {
        std::slice::from_raw_parts(ptr, len)
    };

    println!("Reconstructed slice from raw parts: {:?}", slice);
}

fn main() {
    println!("=== Slice From Raw Parts Demo ===");
    slice_from_raw_demo();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_raw_parts() {
        let data = [1, 2, 3];
        // SAFETY: data pointer and length are completely valid.
        let s = unsafe { std::slice::from_raw_parts(data.as_ptr(), data.len()) };
        assert_eq!(s, &[1, 2, 3]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: ভুল লেন্থ (length) পাস করলে আউট-অব-বাউন্ডস মেমোরি রিড বা আনডিফাইন্ড বিহেভিওর ঘটবে।
// 2. Interview Q: "Why is `from_raw_parts` an unsafe function?"
//    Ans: কারণ কম্পাইলার পয়েন্টারের ভ্যালিডিটি বা লেন্থের সঠিকতা চেক করতে পারে না।
