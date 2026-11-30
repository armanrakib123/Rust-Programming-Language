//! # 018: Return Values in Rust (রিটার্ন ভ্যালু, টেইল এক্সপ্রেশন ও ওনারশিপ)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! C/C++-এ ফাংশনের লোকাল ভেরিয়েবলের অ্যাড্রেস রিটার্ন করলে **Dangling Pointer** তৈরি হয়
//! (যা সবচেয়ে ভয়ঙ্কর মেমোরি বাগগুলোর একটি)। Rust-এ কম্পাইলার লাইফটাইম দিয়ে এটি অসম্ভব করে
//! তোলে—লোকাল ডেটা রিটার্ন করতে হলে তার Ownership ট্রান্সফার (Move) করতে হয়!
//!
//! ## Key Concepts
//! - **Tail Expression**: ফাংশনের শেষ এক্সপ্রেশনে সেমিকোলন `;` না দিলে সেটি স্বয়ংক্রিয়ভাবে রিটার্ন হয়।
//! - **Early Return**: মাঝপথ থেকে বের হতে `return expr;` ব্যবহার করা হয়।
//! - **Idiomatic Error/Optional Return**: `Option<T>` ও `Result<T, E>` (এবং `?` অপারেটর)।

/// Tail expression ব্যবহার করে রিটার্ন (সেমিকোলন নেই!)।
fn clamp_u32(val: u32, min: u32, max: u32) -> u32 {
    if val < min {
        min
    } else if val > max {
        max
    } else {
        val
    }
}

/// লোকাল স্ট্রিং-এর ownership কলারের কাছে নিরাপদে Move করে রিটার্ন করা (No dangling pointer!)।
fn create_session_token(user_id: u64) -> String {
    format!("sess_{:08x}", user_id)
}

/// Early return ও `?` অপারেটর দিয়ে ক্লিন এরর প্রপাগেশন।
fn parse_and_add(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    let x: i32 = a.trim().parse()?; // এরর হলে এখান থেকেই Err রিটার্ন হবে
    let y: i32 = b.trim().parse()?;
    Ok(x + y) // Tail expression: কোনো `return` বা `;` নেই
}

fn main() {
    println!("Clamped 150 in [10, 100]: {}", clamp_u32(150, 10, 100));

    let token = create_session_token(42);
    println!("Session token: {}", token);

    println!("parse_and_add('12', '30') = {:?}", parse_and_add("12", "30"));
    println!("parse_and_add('12', 'x')  = {:?}", parse_and_add("12", "x"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp_boundaries() {
        assert_eq!(clamp_u32(5, 10, 20), 10);
        assert_eq!(clamp_u32(25, 10, 20), 20);
        assert_eq!(clamp_u32(15, 10, 20), 15);
    }

    #[test]
    fn test_parse_and_add() {
        assert_eq!(parse_and_add(" 7 ", " 8 "), Ok(15));
        assert!(parse_and_add("7", "bad").is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Semicolon Trap: ফাংশনের শেষ লাইনে ভুল করে `;` দিয়ে ফেললে এক্সপ্রেশনটি স্টেটমেন্ট হয়ে
//    `()` রিটার্ন করে, এবং কম্পাইলার `mismatched types: expected i32, found ()` এরর দেয়।
// 2. RVO (Return Value Optimization): Rust-এ বড় struct রিটার্ন করলে তা কপি হয় না—কম্পাইলার
//    সরাসরি কলারের স্ট্যাক ফ্রেমেই ভ্যালুটি নির্মাণ করে দেয় (Zero-copy move)।
// 3. Clippy Rule (`clippy::needless_return`): ফাংশনের একদম শেষে অকারণে `return x;` লিখবেন না;
//    ইডিওমেটিক Rust-এ শুধু `x` লিখুন।
