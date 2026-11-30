//! # Immutable Raw Pointers (`*const T`)
//! 
//! এই মডিউলে আমরা `*const T` অর্থাৎ ইমিউটেবল র পয়েন্টার নিয়ে বিস্তারিত আলোচনা করব।
//! 
//! ## Core Concepts:
//! - `*const T` পয়েন্টার দিয়ে মেমোরির ডেটা পড়া যায়, কিন্তু লেখা (write/mutate) যায় না।
//! - একাধিক ইমিউটেবল র পয়েন্টার একই মেমোরি লোকেশন পয়েন্ট করতে পারে।

/// অ্যারে থেকে ইমিউটেবল র পয়েন্টার তৈরি করে রিডিং ডেমো।
fn read_from_const_pointer() {
    let data: [i32; 3] = [10, 20, 30];
    let ptr: *const i32 = data.as_ptr();

    // SAFETY: ptr অ্যারের প্রথম এলিমেন্ট পয়েন্ট করছে এবং অ্যারেটি ভ্যালিড ও লাইভ রয়েছে।
    unsafe {
        println!("Element 0: {}", *ptr);
        println!("Element 1: {}", *ptr.offset(1));
        println!("Element 2: {}", *ptr.offset(2));
    }
}

fn main() {
    println!("=== Immutable Raw Pointers Demo ===");
    read_from_const_pointer();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_const_ptr_offset() {
        let arr = [5, 10, 15];
        let p = arr.as_ptr();
        // SAFETY: p points to valid array elements within bounds.
        unsafe {
            assert_eq!(*p, 5);
            assert_eq!(*p.offset(2), 15);
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: `.offset()` ব্যবহার করার সময় অ্যারে বা বাউন্ডারি অতিক্রম করা মারাত্মক UB।
// 2. Performance: র পয়েন্টার অপারেশন জিরো-কস্ট অ্যাবস্ট্রাকশন মেইনটেইন করে।
