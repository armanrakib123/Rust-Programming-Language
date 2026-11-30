//! # Topic: The `Copy` Trait (`Copy` ট্রেইট ও Implicit Bitwise Copy)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - কোন ডেটা assign করলে Move হবে আর কোনটা automatically Copy হবে, তা নির্ভর করে
//!   `Copy` trait-এর ওপর।
//! - `Copy` শুধুমাত্র ছোট, Stack-only ডেটার জন্য উপযুক্ত; Heap resource ধারণকারী কোনো
//!   টাইপ (`String`, `Vec`, `Box`) কখনোই `Copy` হতে পারে না।
//!
//! ## Core Concepts:
//! - Marker Trait: `Copy`-এর নিজস্ব কোনো method নেই; এটি compiler-কে বলে bitwise copy বৈধ।
//! - Supertrait শর্ত: `Copy` implement করতে হলে `Clone` ও অবশ্যই implement করতে হবে।
//! - `Drop` বনাম `Copy`: যে টাইপ `Drop` implement করে, সেটি **কখনোই** `Copy` হতে পারবে না!
//! - Built-in Copy types: সব integers, floats, `bool`, `char`, shared references (`&T`),
//!   এবং এগুলো দিয়ে গঠিত Tuple / Array / Struct (যদি সব ফিল্ড `Copy` হয়)।

/// সম্পূর্ণ Stack-only struct — তাই `#[derive(Copy, Clone)]` বৈধ ও নিরাপদ।
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub fn distance_squared(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }
}

/// Shared reference `&T`-ও `Copy` implement করে! (কিন্তু `&mut T` কখনো `Copy` নয়!)
pub fn copy_reference_demo(val: &String) -> (&String, &String) {
    let r1 = val;
    let r2 = r1; // r1 move হয়নি, কারণ `&String` হলো `Copy`!
    (r1, r2)
}

fn main() {
    // 1. Primitive integer Copy
    let a = 42;
    let b = a; // bitwise copy
    println!("a = {}, b = {} (উভয়ই বৈধ!)", a, b);

    // 2. Custom Copy Struct
    let p1 = Point2D { x: 3.0, y: 4.0 };
    let p2 = p1; // p1 move হয়নি, copy হয়েছে!
    println!("p1 = {:?}, p2 = {:?}", p1, p2);
    println!("Distance^2 = {}", p1.distance_squared(p2));

    // 3. Array of Copy types is Copy
    let arr1 = [1, 2, 3];
    let arr2 = arr1;
    println!("arr1 = {:?}, arr2 = {:?}", arr1, arr2);

    // 4. Shared reference `&T` is Copy
    let s = String::from("Shared");
    let (ref1, ref2) = copy_reference_demo(&s);
    println!("ref1 = {}, ref2 = {}", ref1, ref2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_copy_semantics() {
        let p1 = Point2D { x: 0.0, y: 0.0 };
        let p2 = Point2D { x: 3.0, y: 4.0 };
        // p1 ও p2 pass-by-value হলেও পরবর্তীতে ব্যবহারযোগ্য কারণ Point2D: Copy
        assert_eq!(p1.distance_squared(p2), 25.0);
        assert_eq!(p1.x, 0.0);
        assert_eq!(p2.y, 4.0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `&T` is `Copy`, `&mut T` is NOT `Copy`: কেন? কারণ `&mut T` যদি `Copy` হতো, তাহলে
//    একই ডেটার দুটো mutable reference তৈরি হয়ে aliasing rule ভেঙে যেত! তাই `&mut T` Move হয়।
// 2. Large `Copy` Struct Performance Trap: `[u8; 1_000_000]` `Copy` হতে পারে, কিন্তু প্রতিবার
//    assign বা function call-এ পুরো 1MB memcpy হবে! বড় ডেটায় `Copy` না দিয়ে `&T` বা `Box<T>` দিন।
// 3. `Drop` vs `Copy` Rule: ইন্টারভিউতে প্রায়ই জিজ্ঞেস করা হয় — "কেন `String` বা `Drop`
//    impl করা টাইপ `Copy` হতে পারে না?" উত্তর: দুবার copy হলে দুটো মালিক তৈরি হবে এবং scope
//    শেষে দুবার `drop()` কল হয়ে double-free হবে।
