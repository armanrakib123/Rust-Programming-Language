//! # Topic: Bitwise Operators (বিটওয়াইজ অপারেটরসমূহ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Bit manipulation ইন্টারভিউর অন্যতম প্রিয় টপিক (Single Number, Counting Bits, Subset generation)।
//! - Permission flags, network packet parsing, এবং embedded register control-এ অপরিহার্য।
//!
//! ## Core Concepts:
//! - Operators: `&` (AND), `|` (OR), `^` (XOR), `!` (NOT — C-এর `~` নয়), `<<` (Left Shift), `>>` (Right Shift)
//! - Unsigned (`u32`) right shift = Logical shift (বামে `0` বসে);
//!   Signed (`i32`) right shift = Arithmetic shift (sign bit preserve হয়)।
//! - Time Complexity: O(1) per bitwise operation

/// Permission flags উদাহরণ (bitmask pattern)
const READ: u8 = 0b0001;    // 1
const WRITE: u8 = 0b0010;   // 2
const EXECUTE: u8 = 0b0100; // 4

/// একটি সংখ্যা 2-এর পাওয়ার (power of two) কিনা তা O(1)-এ চেক করে।
pub fn is_power_of_two(n: u32) -> bool {
    // 2-এর পাওয়ারে কেবল একটি bit 1 থাকে; n & (n - 1) সেই bit মুছে দেয়
    n > 0 && (n & (n - 1)) == 0
}

/// XOR ব্যবহার করে অ্যারের যে সংখ্যাটি শুধু একবার আছে তা খুঁজে বের করে (O(N) time, O(1) space)।
pub fn single_number(nums: &[i32]) -> i32 {
    // x ^ x = 0 এবং x ^ 0 = x; তাই জোড় সংখ্যক উপাদান পরস্পরকে বাতিল করে দেয়
    nums.iter().fold(0, |acc, &x| acc ^ x)
}

/// নির্দিষ্ট position-এ bit set, clear এবং check করার helper।
pub fn toggle_permission(current: u8, flag: u8) -> u8 {
    current ^ flag
}

fn main() {
    // Bitmask দিয়ে permission সেট ও চেক করা
    let mut perms = READ | WRITE;
    println!("Initial perms: {:04b}", perms);
    println!("Has EXECUTE?: {}", (perms & EXECUTE) != 0);

    // EXECUTE যুক্ত করা এবং WRITE মুছে ফেলা
    perms |= EXECUTE;
    perms &= !WRITE;
    println!("Updated perms (after +EXEC, -WRITE): {:04b}", perms);

    // Toggle permission
    perms = toggle_permission(perms, WRITE);
    println!("After toggle WRITE: {:04b}", perms);

    // Bitwise shifts
    let val: u8 = 0b0000_0101; // 5
    println!("5 << 2 = {} ({:08b})", val << 2, val << 2); // 5 * 4 = 20
    println!("20 >> 1 = {}", (val << 2) >> 1);            // 20 / 2 = 10

    // Built-in fast bit methods (CPU POPCNT / TZCNT instruction ব্যবহার করে)
    println!("13-এর মধ্যে set bits: {}", 13u32.count_ones());
    println!("16 is power of two?: {}", is_power_of_two(16));
    println!("Single number in [4,1,2,1,2]: {}", single_number(&[4, 1, 2, 1, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_power_of_two() {
        assert!(!is_power_of_two(0));
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(1024));
        assert!(!is_power_of_two(18));
    }

    #[test]
    fn test_single_number() {
        assert_eq!(single_number(&[2, 2, 1]), 1);
        assert_eq!(single_number(&[4, 1, 2, 1, 2]), 4);
    }

    #[test]
    fn test_permissions() {
        let p = READ | EXECUTE;
        assert_ne!(p & READ, 0);
        assert_eq!(p & WRITE, 0);
        let toggled = toggle_permission(p, READ);
        assert_eq!(toggled & READ, 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust uses `!` instead of `~`: Bitwise NOT করার জন্য C/Java-এর `~x` কাজ করবে না, `!x` লিখুন।
// 2. Shift Overflow: `1u32 << 32` করলে Debug mode-এ panic হয়! বড় shift-এর জন্য
//    `checked_shl` বা `wrapping_shl` ব্যবহার করুন।
// 3. Bitwise Precedence: `==`-এর precedence `&`-এর চেয়ে বেশি! তাই `flags & MASK == MASK`
//    ভুল হতে পারে; সবসময় `(flags & MASK) == MASK` লিখুন।
