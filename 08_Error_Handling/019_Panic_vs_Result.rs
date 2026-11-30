//! # `panic!` vs `Result` - কখন কোনটি বেছে নেবেন (আর্কিটেকচারাল ডিসিশন গাইড)
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! সিস্টেম ডিজাইন ও Rust ইন্টারভিউতে এটি সবচেয়ে গুরুত্বপূর্ণ প্রশ্নগুলোর একটি। ভুল জায়গায় `panic!`
//! ব্যবহার করলে পুরো সার্ভার ডাউন (Denial of Service) হতে পারে; আবার প্রোগ্রামের নিজস্ব বাগে `Result`
//! ফেরত দিলে জটিল, টেস্ট-অযোগ্য এবং বিভ্রান্তিকর কোড তৈরি হয়।
//!
//! ## Decision Matrix (সিদ্ধান্তের নীতিমালা):
//! - **`Result<T, E>` ব্যবহার করুন যখন**:
//!   ১. ইনপুট বাইরে থেকে আসছে (User input, Network, File, Env vars, CLI args)।
//!   ২. ব্যর্থতা স্বাভাবিক ও প্রত্যাশিত (যেমন Key not found, Timeout, Insufficient balance)।
//!   ৩. কলার কোড ত্রুটি সামলে বিকল্প পথ নিতে বা সুন্দরভাবে ইউজারকে জানাতে পারবে।
//! - **`panic!` ব্যবহার করুন যখন**:
//!   ১. প্রোগ্রামের ভেতরের Contract/Invariant ভঙ্গ হয়েছে (Caller bug বা Logic bug)।
//!   ২. উদাহরণ: প্রাইভেট হেল্পারে অসম্ভব ইনডেক্স বা `debug_assert!` চেক।
//!   ৩. প্রোটোটাইপ, টেস্ট, বা কনস্ট্যান্ট স্ট্যাটিক ডেটা যা কম্পাইল টাইমেই নিশ্চিত।
//!   ৪. এমন স্টেট করাপশন যেখানে চালিয়ে যাওয়া ডাটা নষ্ট করার চেয়েও বিপজ্জনক।

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum AuthError {
    EmptyUsername,
    UserNotFound,
    InvalidPassword,
}

/// ডোমেইন লজিক: বাইরের ইনপুটের জন্য অবশ্যই `Result`।
/// কখনোই ভুল পাসওয়ার্ড বা অনুপস্থিত ইউজারের জন্য `panic!` করা যাবে না (নতুবা অ্যাটাকার DoS ঘটাবে!)।
fn authenticate_user(
    users: &HashMap<&str, &str>,
    username: &str,
    password: &str,
) -> Result<(), AuthError> {
    if username.trim().is_empty() {
        return Err(AuthError::EmptyUsername);
    }
    let stored_pw = users.get(username).ok_or(AuthError::UserNotFound)?;
    if *stored_pw != password {
        return Err(AuthError::InvalidPassword);
    }
    Ok(())
}

/// একটি টাইপ-সেফ রিং বাফার (RingBuffer): কন্সট্রাকশনে Result বনাম প্রাইভেট Invariant-এ panic/assert।
struct RingBuffer<T> {
    data: Vec<Option<T>>,
    capacity: usize,
    head: usize,
    len: usize,
}

impl<T> RingBuffer<T> {
    /// পাবলিক কন্সট্রাক্টর: ইউজার `capacity = 0` দিলে প্যানিক না করে `Result` দেওয়া নিরাপদ,
    /// অথবা যদি এটি টাইপ কন্ট্রাক্ট হয় তবে স্পষ্টভাবে ডকুমেন্ট করা হয়। এখানে আমরা `Result` দিচ্ছি।
    pub fn try_new(capacity: usize) -> Result<Self, &'static str> {
        if capacity == 0 {
            return Err("RingBuffer capacity অবশ্যই >= 1 হতে হবে");
        }
        let mut data = Vec::with_capacity(capacity);
        data.resize_with(capacity, || None);
        Ok(Self {
            data,
            capacity,
            head: 0,
            len: 0,
        })
    }

    pub fn push(&mut self, item: T) {
        // অভ্যন্তরীণ Invariant: capacity >= 1 এবং head < capacity সর্বদা সত্য হতেই হবে!
        // যদি না হয়, তবে এটি আমাদের নিজস্ব কোডের বাগ—তাই debug_assert! ব্যবহার।
        debug_assert!(self.capacity > 0 && self.head < self.capacity);

        let write_idx = (self.head + self.len) % self.capacity;
        if self.len == self.capacity {
            // সবচেয়ে পুরোনো এলিমেন্ট ওভাররাইট করা হচ্ছে
            self.head = (self.head + 1) % self.capacity;
        } else {
            self.len += 1;
        }
        self.data[write_idx] = Some(item);
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None; // খালি বাফার থেকে pop কোনো ত্রুটি নয়, এটি Option::None!
        }
        let item = self.data[self.head].take();
        self.head = (self.head + 1) % self.capacity;
        self.len -= 1;
        item
    }
}

fn main() {
    println!("=== panic! vs Result আর্কিটেকচারাল ডেমো ===");

    // ১. বাইরের ইনপুটের জন্য Result (DoS-সুরক্ষিত)
    let mut users = HashMap::new();
    users.insert("admin", "s3cr3t");

    println!("লগইন (সঠিক): {:?}", authenticate_user(&users, "admin", "s3cr3t"));
    println!("লগইন (ভুল পাসওয়ার্ড): {:?}", authenticate_user(&users, "admin", "wrong"));
    println!("লগইন (খালি নাম): {:?}", authenticate_user(&users, "  ", "123"));

    // ২. RingBuffer ব্যবহার: invalid capacity-তে Result, pop()-এ Option
    assert!(RingBuffer::<i32>::try_new(0).is_err());
    let mut rb = RingBuffer::try_new(2).expect("capacity 2 সর্বদা বৈধ");
    rb.push(10);
    rb.push(20);
    rb.push(30); // 10 কে ওভাররাইট করবে
    println!("RingBuffer pop 1: {:?}", rb.pop());
    println!("RingBuffer pop 2: {:?}", rb.pop());
    println!("RingBuffer pop 3 (খালি): {:?}", rb.pop());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_never_panics_on_bad_input() {
        let users = HashMap::from([("alice", "pass")]);
        assert_eq!(authenticate_user(&users, "", "pass"), Err(AuthError::EmptyUsername));
        assert_eq!(authenticate_user(&users, "bob", "pass"), Err(AuthError::UserNotFound));
        assert_eq!(authenticate_user(&users, "alice", "wrong"), Err(AuthError::InvalidPassword));
        assert_eq!(authenticate_user(&users, "alice", "pass"), Ok(()));
    }

    #[test]
    fn test_ring_buffer_lifecycle() {
        assert!(RingBuffer::<i32>::try_new(0).is_err());
        let mut rb = RingBuffer::try_new(2).unwrap();
        rb.push(1);
        rb.push(2);
        rb.push(3);
        assert_eq!(rb.pop(), Some(2));
        assert_eq!(rb.pop(), Some(3));
        assert_eq!(rb.pop(), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust Standard Library-তে Index (`vec[i]`) প্যানিক করে কারণ প্রতিবার `Result` চেক করা অনেক ধীর ও
//    অসুবিধাজনক, এবং ভুল ইনডেক্স সাধারণত প্রোগ্রামের বাগ। কিন্তু নিরাপদ বিকল্প হিসেবে `.get(i)` দেওয়া আছে।
// ২. কখনোই নেটওয়ার্ক সার্ভারের রিকোয়েস্ট হ্যান্ডলারে `.unwrap()` রাখবেন না—একটি ম্যালিশিয়াস রিকোয়েস্ট
//    সার্ভার থ্রেডকে ক্র্যাশ করিয়ে দিতে পারে (Security Vulnerability: CWE-248 / DoS)।
// ৩. `debug_assert!` কেবল Debug বিল্ড ও টেস্টে চলে, Release বিল্ডে কম্পাইল হয়ে বাদ পড়ে যায়—তাই
//    হাই-পারফরম্যান্স হট লুপে অভ্যন্তরীণ ইনভ্যারিয়েন্ট চেকের জন্য এটি চমৎকার!
