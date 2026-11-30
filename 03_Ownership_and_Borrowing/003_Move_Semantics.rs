//! # Topic: Move Semantics (মুভ সেমান্টিকস)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - C++11-এ move semantics opt-in (`std::move`) এবং moved-from object ব্যবহার করলে
//!   Undefined Behavior বা empty state হতে পারে। Rust-এ move-ই **default** এবং compiler
//!   moved-from variable ব্যবহার করা সম্পূর্ণ নিষিদ্ধ করে (Compile Error)!
//! - মেমরিতে Move বলতে কেবল Stack-এর 24 bytes (pointer, len, capacity) বিট-কপি হওয়া
//!   বোঝায় — Heap-এর ডেটা কপি হয় না! তাই Move হলো **O(1)** অপারেশন।
//!
//! ## Core Concepts:
//! - Move on assignment (`let b = a;`)
//! - Move on function call (`take(a);`)
//! - Partial Move (একটি struct-এর একটি ফিল্ড move করলে পুরো struct-টা আংশিক invalid হয়)

#[derive(Debug)]
pub struct UserSession {
    pub user_id: u64,     // Copy type (u64)
    pub token: String,    // Non-Copy Heap type (String)
}

/// Partial Move প্রদর্শন: `token` (String) move হয়ে গেলেও `user_id` (Copy) ব্যবহার করা যায়!
pub fn extract_token_demo(session: UserSession) -> (u64, String) {
    // কেবল `token` move হলো; `session` এখন partially moved state-এ আছে
    let extracted_token = session.token;

    // `session.user_id` এখনো অক্ষত (কারণ এটি Copy এবং move হয়নি)
    let uid = session.user_id;

    // কিন্তু পুরো `session` আর একসাথে ব্যবহার বা print করা যাবে না!
    // println!("{:?}", session); // <-- Compile Error: borrow of partially moved value
    (uid, extracted_token)
}

/// Conditional move: ব্রাঞ্চ অনুযায়ী move হলে compiler static analysis দিয়ে ট্র্যাক করে।
pub fn conditional_consume(flag: bool, text: String) -> usize {
    if flag {
        let moved = text;
        return moved.len();
    }
    // যেহেতু `flag == true` হলে `return` হয়ে গেছে, তাই এখানে `text` এখনো valid!
    text.capacity()
}

fn main() {
    let v1 = vec![10, 20, 30, 40];
    // Move: কেবল Stack-এ ptr+len+cap কপি হয় (O(1)), Heap array কপি হয় না
    let v2 = v1;
    println!("v2 owns the vector: {:?}", v2);

    let sess = UserSession {
        user_id: 101,
        token: String::from("jwt_secret_xyz"),
    };
    let (id, tok) = extract_token_demo(sess);
    println!("Extracted uid={}, token={}", id, tok);

    let cap = conditional_consume(false, String::from("hello"));
    println!("Conditional non-moved capacity: {}", cap);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_partial_move() {
        let sess = UserSession {
            user_id: 7,
            token: String::from("abc"),
        };
        assert_eq!(extract_token_demo(sess), (7, String::from("abc")));
    }

    #[test]
    fn test_conditional_consume() {
        assert_eq!(conditional_consume(true, String::from("rust")), 4);
        assert!(conditional_consume(false, String::from("rust")) >= 4);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Move in Loops: `for x in vec` লিখলে `vec` লুপের ভেতরে move হয়ে যায়। আর লুপের ভেতরে
//    কোনো non-Copy ভ্যালু একবার move করলে দ্বিতীয় iteration-এ compiler error দেবে।
// 2. Move is Shallow Bitwise Copy + Invalidation: ইন্টারভিউতে বলুন — "Rust move হলো
//    Stack-level bitwise copy (memcpy) যেখানে source variable-কে statically invalidate
//    করা হয়, ফলে কোনো deep copy বা destructor call ছাড়াই O(1)-এ ownership transfer হয়।"
// 3. `std::mem::take` / `std::mem::replace`: `&mut T` থেকে ownership বের করে নিতে হলে
//    (যেমন Linked List বা Tree node swap-এ) `std::mem::take` বা `replace` ব্যবহার করুন।
