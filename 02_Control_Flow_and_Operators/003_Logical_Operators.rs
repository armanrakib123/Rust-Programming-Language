//! # Topic: Logical Operators (লজিক্যাল বা যৌক্তিক অপারেটরসমূহ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Short-circuit evaluation (`&&` এবং `||`) ব্যবহার করে null/bounds check আগে করলে
//!   runtime panic বা অপ্রয়োজনীয় ভারী computation এড়ানো যায়।
//! - De Morgan's Laws ব্যবহার করে জটিল conditional logic সহজ ও readable করা হয়।
//!
//! ## Core Concepts:
//! - Operators: `&&` (Logical AND), `||` (Logical OR), `!` (Logical NOT)
//! - Short-circuiting: বাম পাশের ফলাফল যথেষ্ট হলে ডান পাশের expression execute হয় না।
//! - Rust strictness: কোনো `i32` বা `String` সরাসরি boolean হিসেবে কাজ করে না (no truthy/falsy)।

/// Short-circuit evaluation ব্যবহার করে নিরাপদে slice-এর একটি index চেক করে।
pub fn is_positive_at(nums: &[i32], idx: usize) -> bool {
    // idx < nums.len() false হলে ডান পাশের nums[idx] কখনোই execute হবে না,
    // ফলে index-out-of-bounds panic হবে না!
    idx < nums.len() && nums[idx] > 0
}

/// একটি ব্যয়বহুল validation function (side-effect দেখানোর জন্য)।
fn expensive_db_check(user_id: u32) -> bool {
    println!("  [DB Query চলছে] user_id={}", user_id);
    user_id % 2 == 0
}

/// Access control যাচাই: admin হলে DB check এড়িয়ে যায় (short-circuit OR)।
pub fn can_access_resource(is_admin: bool, is_banned: bool, user_id: u32) -> bool {
    // নিষিদ্ধ ইউজার হলেই সাথে সাথে false
    if is_banned {
        return false;
    }
    // is_admin true হলে ||-এর ডান পাশ execute হবে না
    is_admin || expensive_db_check(user_id)
}

/// De Morgan's Law উদাহরণ: `!(a && b) == !a || !b`
pub fn is_invalid_range(val: i32, min: i32, max: i32) -> bool {
    // !(val >= min && val <= max) এর সমতুল্য:
    val < min || val > max
}

fn main() {
    let data = [10, -5, 25];
    println!("Index 2 positive?: {}", is_positive_at(&data, 2));
    println!("Index 99 positive?: {}", is_positive_at(&data, 99));

    println!("Admin access:");
    let access1 = can_access_resource(true, false, 7);
    println!("Result: {}\n", access1);

    println!("Normal user access:");
    let access2 = can_access_resource(false, false, 8);
    println!("Result: {}\n", access2);

    // Logical NOT (`!`) কেবল bool-এর জন্য (bitwise NOT-ও `!` ব্যবহার করে integer-এ)
    let is_ready = false;
    println!("!is_ready = {}", !is_ready);
    println!("Is 150 out of [0, 100]?: {}", is_invalid_range(150, 0, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_circuit_bounds() {
        let arr = [5, -2, 0];
        assert!(is_positive_at(&arr, 0));
        assert!(!is_positive_at(&arr, 1));
        assert!(!is_positive_at(&arr, 100)); // কোনো panic হওয়া উচিত নয়
    }

    #[test]
    fn test_access_control() {
        assert!(!can_access_resource(true, true, 1));
        assert!(can_access_resource(true, false, 1));
        assert!(can_access_resource(false, false, 4));
        assert!(!can_access_resource(false, false, 3));
    }

    #[test]
    fn test_de_morgan_range() {
        assert!(!is_invalid_range(50, 0, 100));
        assert!(is_invalid_range(-1, 0, 100));
        assert!(is_invalid_range(101, 0, 100));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. No Truthy/Falsy Values: C/C++/JS/Python-এর মতো `if count` বা `if !ptr` Rust-এ কাজ করে না;
//    অবশ্যই `if count != 0` লিখতে হবে। এটি অনেক subtle bug আটকায়।
// 2. `&` vs `&&`: `bool`-এর ওপর `&` এবং `|` করলে উভয় পাশই evaluate হয় (no short-circuit)।
//    তাই boolean logic-এ সবসময় `&&` ও `||` ব্যবহার করুন।
// 3. Operator Precedence: `&&`-এর precedence `||`-এর চেয়ে বেশি। জটিল condition-এ
//    সবসময় parenthesis `(...)` ব্যবহার করুন readability বাড়াতে।
