//! # Topic: `if-else` and `else if` Expressions
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - `let val = if cond { a } else { b };` প্যাটার্ন immutable initialization নিশ্চিত করে,
//!   যাতে variable প্রথমে uninitialized বা `mut` হিসেবে declare করতে না হয়।
//! - Type safety: `if` ও `else` উভয় শাখাকে (arms) অবশ্যই একই টাইপ রিটার্ন করতে হবে।
//!
//! ## Core Concepts:
//! - Expression assignment: `if ... else if ... else`
//! - Diverging branches (`return`, `break`, `panic!`) যেকোনো টাইপের সাথে compatible (`!` never type)।
//! - Semicolon না দিলে block-এর শেষ expression রিটার্ন হয়।

/// Dynamic pricing tier নির্ণয়: `if-else if-else` expression হিসেবে সরাসরি রিটার্ন।
pub fn calculate_discount_percent(order_amount: u32, is_vip: bool) -> u32 {
    let base_discount = if order_amount >= 5000 {
        20
    } else if order_amount >= 2000 {
        10
    } else if order_amount >= 500 {
        5
    } else {
        0 // শেষ `else` থাকা বাধ্যতামূলক যখন expression থেকে ভ্যালু নেওয়া হয়
    };

    if is_vip {
        base_discount + 5
    } else {
        base_discount
    }
}

/// Diverging branch (`return` বা `panic!`) কীভাবে যেকোনো টাইপের সাথে মেলে তার উদাহরণ।
pub fn parse_positive_port(raw: i32) -> Result<u16, &'static str> {
    let port: u16 = if raw > 0 && raw <= 65535 {
        raw as u16
    } else {
        // `return` এর টাইপ `!` (Never type), যা `u16`-এর সাথে মিলে যায়!
        return Err("অবৈধ port নম্বর (1..=65535 এর মধ্যে হতে হবে)");
    };

    Ok(port)
}

fn main() {
    let amount = 2500;
    let vip = true;
    let discount = calculate_discount_percent(amount, vip);
    println!("Order: {}, VIP: {} => Discount: {}%", amount, vip, discount);

    // `let` সহ expression হিসেবে ব্যবহার (immutable variable)
    let status = if discount >= 15 {
        "High Value Tier"
    } else {
        "Standard Tier"
    };
    println!("Customer status: {}", status);

    println!("Port 8080 => {:?}", parse_positive_port(8080));
    println!("Port -1 => {:?}", parse_positive_port(-1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discount_tiers() {
        assert_eq!(calculate_discount_percent(6000, false), 20);
        assert_eq!(calculate_discount_percent(2000, true), 15);
        assert_eq!(calculate_discount_percent(300, false), 0);
    }

    #[test]
    fn test_parse_port() {
        assert_eq!(parse_positive_port(443), Ok(443));
        assert!(parse_positive_port(0).is_err());
        assert!(parse_positive_port(70000).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Type Mismatch Error: `let x = if cond { 5 } else { "five" };` compile হবে না।
//    উভয় arm-কে একই type দিতে হবে।
// 2. Trailing Semicolon Trap: `if cond { 5; } else { 10 }` দিলে প্রথম arm `()` রিটার্ন
//    করবে এবং type error হবে। Expression রিটার্ন করতে শেষ লাইনে `;` দেবেন না।
// 3. `match` vs `else if`: ৩টির বেশি `else if` চেইন হলে এবং শর্তগুলো discrete মান/রেঞ্জ
//    হলে `match` ব্যবহার করা বেশি idiomatic ও readable।
