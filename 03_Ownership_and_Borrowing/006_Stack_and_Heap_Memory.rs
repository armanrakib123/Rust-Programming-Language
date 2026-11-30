//! # Topic: Stack and Heap Memory Layout (স্ট্যাক ও হিপ মেমরি আর্কিটেকচার)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Cache locality, latency, ও allocation overhead বোঝার জন্য Stack বনাম Heap-এর
//!   মেমরি লেআউট স্পষ্ট থাকা জরুরি।
//! - High-frequency trading বা low-latency backend-এ অপ্রয়োজনীয় Heap allocation
//!   কমাতে Stack বা `Box<[T]>` / Small-buffer optimization ব্যবহার করা হয়।
//!
//! ## Core Concepts:
//! - **Stack**: Fixed-size (compile-time জানা), LIFO, অতি দ্রুত (শুধু stack pointer সরানো),
//!   কিন্তু আকার সীমিত (সাধারণত 2–8 MB)।
//! - **Heap**: Dynamic size বা large data, allocator (`malloc`/jemalloc) দিয়ে বরাদ্দ,
//!   pointer-এর মাধ্যমে অ্যাক্সেস (`Box<T>`, `String`, `Vec<T>`)।
//! - `String` / `Vec<T>` লেআউট: Stack-এ ২৪ বাইট (64-bit OS: `ptr` + `len` + `cap`) এবং
//!   প্রকৃত bytes থাকে Heap-এ।

use std::mem::{size_of, size_of_val};

#[derive(Debug)]
pub struct Node {
    pub value: i32,
    // Recursive type-এ আকার compile-time-এ অসীম হতো, তাই `Box` দিয়ে Heap indirection!
    pub next: Option<Box<Node>>,
}

/// Stack frame vs Heap allocation-এর ঠিকানা ও আকার প্রদর্শন করে।
pub fn inspect_memory_layout() {
    let stack_num: i64 = 42;
    let stack_arr: [u8; 16] = [1; 16];

    let boxed_num: Box<i64> = Box::new(42);
    let heap_vec: Vec<i32> = vec![10, 20, 30, 40];
    let heap_str: String = String::from("Rust Memory Model");

    println!("--- Stack Sizes (size_of) ---");
    println!("i64 stack size: {} bytes", size_of_val(&stack_num));
    println!("[u8; 16] stack size: {} bytes", size_of_val(&stack_arr));
    println!("Box<i64> stack pointer size: {} bytes", size_of::<Box<i64>>());
    println!("Vec<i32> stack header size: {} bytes (ptr+len+cap)", size_of::<Vec<i32>>());
    println!("String stack header size: {} bytes (ptr+len+cap)", size_of::<String>());

    println!("\n--- Memory Addresses (Stack vs Heap) ---");
    println!("stack_num address: {:p}", &stack_num);
    println!("boxed_num stack var address: {:p}, heap target address: {:p}", &boxed_num, &*boxed_num);
    println!("heap_vec stack header: {:p}, heap buffer: {:p}", &heap_vec, heap_vec.as_ptr());
    println!("heap_str stack header: {:p}, heap buffer: {:p}", &heap_str, heap_str.as_ptr());
}

fn main() {
    inspect_memory_layout();

    // Box দিয়ে Linked List তৈরি (Heap allocation)
    let list = Node {
        value: 1,
        next: Some(Box::new(Node {
            value: 2,
            next: None,
        })),
    };
    println!("\nLinked list head value: {}", list.value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pointer_and_header_sizes() {
        let ptr_size = size_of::<usize>();
        assert_eq!(size_of::<Box<i64>>(), ptr_size);
        // Vec ও String Stack-এ ৩টি machine word রাখে: pointer, capacity, length
        assert_eq!(size_of::<Vec<u8>>(), 3 * ptr_size);
        assert_eq!(size_of::<String>(), 3 * ptr_size);
    }

    #[test]
    fn test_box_deref() {
        let b = Box::new(99);
        assert_eq!(*b, 99);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Stack Overflow Prevention: খুব বড় অ্যারে (যেমন `let huge = [0u8; 10_000_000];`)
//    Stack-এ বানালে thread stack overflow হয়ে crash করবে; বড় ডেটা সবসময় `vec![0u8; 10_000_000]`
//    বা `Box` দিয়ে Heap-এ রাখুন।
// 2. String vs &str Size: `String` Stack-এ 3 words (ptr, len, cap), কিন্তু `&str`
//    (fat pointer) Stack-এ 2 words (ptr, len) নেয়।
// 3. Reallocation Cost: `Vec` বা `String`-এর `len == cap` হলে নতুন element push করলে
//    allocator দ্বিগুণ capacity নিয়ে নতুন heap block নেয় ও পুরোনো ডেটা কপি করে; তাই
//    আগে থেকে সাইজ জানলে `Vec::with_capacity(n)` ব্যবহার করুন।
