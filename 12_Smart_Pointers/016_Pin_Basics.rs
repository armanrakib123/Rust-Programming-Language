//! # 016: `Pin<P>` Basics (মেমরিতে অবস্থান স্থির রাখা ও Self-Referential Structs)
//!
//! Rust-এ সাধারণত সব ভ্যালুই Move-যোগ্য (অর্থাৎ মেমরির এক ঠিকানা থেকে অন্য ঠিকানায় `memcpy` করা যায়)।
//! কিন্তু **Self-Referential Struct** (যেমন এমন struct যার একটি ফিল্ড নিজেরই আরেকটি ফিল্ডের pointer ধরে রাখে)
//! যদি মেমরিতে Move হয়ে যায়, তবে ভেতরের pointer-টি পুরনো ঠিকানায় (Dangling Pointer) আটকে থাকবে!
//! `Pin<P>` একটি Wrapper যা গ্যারান্টি দেয় যে ভেতরের ডেটা মেমরিতে আর Move হবে না (যদি না সেটি `Unpin` হয়)।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - **Async/Await-এর ভিত্তি**: Rust-এ `async fn` কম্পাইল হয়ে একটি State Machine (Future) তৈরি করে যা প্রায়ই
//!   self-referential হয়! তাই `Future::poll(self: Pin<&mut Self>, ...)`-এ `Pin` অপরিহার্য।
//! - Intrusive linked lists এবং DMA/Hardware buffers।

use std::marker::PhantomPinned;
use std::pin::Pin;
use std::ptr::NonNull;

/// একটি Self-Referential Struct।
/// `PhantomPinned` যোগ করায় এটি স্বয়ংক্রিয়ভাবে `!Unpin` হয়েছে, অর্থাৎ Pin করার পর আর move করা যাবে না!
struct SelfReferential {
    data: String,
    // নিজের `data` ফিল্ডের দিকে নির্দেশকারী pointer
    self_ptr: NonNull<String>,
    _pin: PhantomPinned,
}

impl SelfReferential {
    /// সরাসরি Heap-এ `Pin<Box<Self>>` হিসেবে তৈরি করে—তাই stack থেকে move হওয়ার আগেই ঠিকানা স্থির হয়।
    fn new(text: &str) -> Pin<Box<Self>> {
        let mut boxed = Box::pin(Self {
            data: text.to_string(),
            self_ptr: NonNull::dangling(), // সাময়িক placeholder
            _pin: PhantomPinned,
        });

        // এখন অবজেক্টটি Heap-এ স্থির (pinned) আছে। ভেতরের ফিল্ডের আসল ঠিকানা সেট করা হলো।
        let ptr = NonNull::from(&boxed.data);
        // SAFETY: আমরা শুধু `self_ptr` আপডেট করছি, পুরো struct-কে memory থেকে move করছি না।
        unsafe {
            let mut_ref = Pin::get_unchecked_mut(boxed.as_mut());
            mut_ref.self_ptr = ptr;
        }
        boxed
    }

    fn data(&self) -> &str {
        &self.data
    }

    fn via_self_ptr(&self) -> &str {
        // SAFETY: অবজেক্টটি Pin করা, তাই `data` কখনো move হয়নি এবং `self_ptr` বৈধ।
        unsafe { self.self_ptr.as_ref() }
    }
}

fn main() {
    let pinned_obj = SelfReferential::new("পিন করা সেল্ফ-রেফারেন্সিয়াল ডেটা");
    println!("সরাসরি data: {}", pinned_obj.data());
    println!("self_ptr দিয়ে পড়া data: {}", pinned_obj.via_self_ptr());

    // নিচের লাইনটি আনকমেন্ট করলে Compile Error হবে কারণ `SelfReferential` হলো `!Unpin`!
    // let moved = *pinned_obj; // ERROR: cannot move out of dereference of Pin<Box<SelfReferential>>

    // কিন্তু সাধারণ টাইপ (যেমন `i32` বা `String`) হলো `Unpin`, তাই Pin করলেও তাদের mutable ref পাওয়া যায়:
    let mut num = 42;
    let mut pinned_num = Pin::new(&mut num);
    *pinned_num.as_mut() += 8;
    println!("Unpin টাইপ (i32) Pin-এর ভেতর আপডেট: {}", *pinned_num);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_self_referential_pointer_matches_data_address() {
        let obj = SelfReferential::new("rust-async-pin");
        let direct_addr = &obj.data as *const String;
        let ptr_addr = obj.self_ptr.as_ptr() as *const String;

        assert_eq!(direct_addr, ptr_addr);
        assert_eq!(obj.data(), obj.via_self_ptr());
    }

    #[test]
    fn test_moving_pin_box_does_not_move_heap_pointee() {
        let obj1 = SelfReferential::new("stable-heap-addr");
        let addr_before = &obj1.data as *const String;

        // এখানে শুধু Box pointer-টি stack-এ move হচ্ছে; Heap-এর আসল ডেটা একই ঠিকানায় আছে!
        let obj2 = obj1;
        let addr_after = &obj2.data as *const String;

        assert_eq!(addr_before, addr_after);
        assert_eq!(obj2.via_self_ptr(), "stable-heap-addr");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `Pin` কোনো নতুন memory allocation করে না বা আলাদা pointer নয়—এটি একটি **Type-level contract** (Wrapper)।
// ২. `Unpin` হলো Auto Trait! প্রায় সব Rust টাইপ (i32, String, Vec) স্বয়ংক্রিয়ভাবে `Unpin`।
//    `Unpin` টাইপকে `Pin` করলেও সেটি Move করা নিরাপদ—তাই কেবল `PhantomPinned` বা compiler-generated `Future`-ই `!Unpin` হয়।
// ৩. Stack pinning (`pin!` macro in `std::pin::pin!`) Heap allocation ছাড়াই `!Unpin` Future poll করতে দারুণ।
