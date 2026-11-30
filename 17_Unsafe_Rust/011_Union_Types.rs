//! # Union Types in Rust (ইউনিয়ন ডেটাত্ব ও ব্যবহার)
//! 
//! এই মডিউলে আমরা সি-স্টাইল `union` নিয়ে কাজ করব।
//! 
//! ## Core Concepts:
//! - ইউনিয়নের সমস্ত ফিল্ড একই মেমোরি লোকেশন শেয়ার করে। ইউনিয়নের সাইজ তার সবচেয়ে বড় ফিল্ডের সমান হয়।
//! - রাস্টের ইউনিয়ন ফিল্ড এক্সেস করা সবসময় `unsafe` কারণ কম্পাইলার ট্র্যাক করতে পারে না বর্তমানে কোন ফিল্ডটি ইনিশিয়ালাইজড আছে।

#[repr(C)]
union MyUnion {
    i: i32,
    f: f32,
}

fn main() {
    println!("=== Union Types Demo ===");
    
    let u = MyUnion { i: 12345 };

    // SAFETY: আমরা জানি `i` ফিল্ডটি এই মুহূর্তে সেট করা হয়েছে।
    unsafe {
        println!("Union as i32: {}", u.i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_union_size() {
        assert_eq!(std::mem::size_of::<MyUnion>(), 4);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: একটি ফিল্ডে ভ্যালু লিখে অন্য ফিল্ড থেকে পড়া (Type Punning) Undefined Behavior ঘটাতে পারে যদি না প্রপার কেয়ার নেওয়া হয়।
// 2. Interview Q: "How do unions differ from enums?"
//    Ans: Enums ট্যাগড ইউনিয়ন (discriminated union) যা মেমোরিতে ডিসক্রিমিনেটর ট্যাগসহ সেফলি স্টোর হয়, কিন্তু plain unions কোনো ট্যাগ রাখে না।
