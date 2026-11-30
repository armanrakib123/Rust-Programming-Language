//! # Implementing `Send` Manually (সেন্ড ট্রেইটের ম্যানুয়াল ইমপ্লিমেন্টেশন)
//! 
//! এই মডিউলে আমরা শিখব কীভাবে একটি কাস্টম স্ট্রাকচারের জন্য `Send` ট্রেইট ম্যানুয়ালি ইমপ্লিমেন্ট করতে হয়।
//! 
//! ## Core Concepts:
//! - `Send` ট্রেইট নির্দেশ করে যে টাইপটির ওনারশিপ (ownership) এক থ্রেড থেকে অন্য থ্রেডে নিরাপদে ট্রান্সফার করা যায়।
//! - র পয়েন্টার (`*const T`, `*mut T`) ডিফল্টভাবে `!Send` এবং `!Unpin` হয়। যদি আমাদের কাস্টম স্ট্রাকচারে র পয়েন্টার থাকে কিন্তু আমরা জানি এটি থ্রেড-সেফ, তবে ম্যানুয়ালি `unsafe impl Send` করতে হয়।

struct MyBox<T> {
    ptr: *mut T,
}

// SAFETY: MyBox-এর ওনার যদি থ্রেড ট্রান্সফার করতে পারেন এবং ডেটা এক্সেস প্রপারলি সিনক্রোনাইজড হয়, তবে এটি Send।
unsafe impl<T: Send> Send for MyBox<T> {}

fn main() {
    println!("=== Implementing Send Manually Demo ===");
    let _boxed = MyBox { ptr: Box::into_raw(Box::new(10)) };
    println!("MyBox created and marked as Send successfully.");
    
    // Cleanup to prevent memory leak
    // SAFETY: ptr is valid and was created via Box::into_raw.
    let _ = unsafe { Box::from_raw(_boxed.ptr) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send<T: Send>() {}

    #[test]
    fn test_mybox_send() {
        assert_send::<MyBox<i32>>();
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: ভুলভাবে `Send` ইমপ্লিমেন্ট করলে মাল্টি-থ্রেডেড কোডে ডেটা রেস এবং ক্রাশ ঘটতে পারে।
// 2. Interview Q: "Which types are automatically `!Send`?"
//    Ans: `Rc<T>`, raw pointers (`*const T`, `*mut T`), এবং সেলফ-রেফারেন্সিয়াল স্ট্রাকচার।
