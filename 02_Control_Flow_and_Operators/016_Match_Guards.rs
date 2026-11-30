//! # Topic: Match Guards (`match` গার্ড — `if condition`)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - কেবল structural pattern matching দিয়ে জটিল runtime শর্ত (যেমন `x > y`,
//!   `vec.is_empty()`, বা threshold তুলনা) প্রকাশ করা যায় না।
//! - Match guard (`pattern if extra_condition => ...`) একই সাথে pattern destructuring
//!   এবং dynamic boolean শর্ত যাচাই করতে দেয়।
//!
//! ## Core Concepts:
//! - Syntax: `Pattern if boolean_expr => result`
//! - Exhaustiveness checker match guard-এর boolean শর্তগুলো বিশ্লেষণ করে না,
//!   তাই guard-যুক্ত arm-এর নিচে অবশ্যই একটি fallback arm থাকতে হবে।
//! - OR pattern-এর সাথে guard: `(4 | 5 | 6) if flag` পুরো group-টির ওপর প্রযোজ্য হয়।

/// Cartesian plane-এ একটি বিন্দুর (x, y) বৈশিষ্ট্য নির্ণয় করে।
pub fn classify_point(point: (i32, i32)) -> &'static str {
    match point {
        (0, 0) => "Origin (মূলবিন্দু)",
        (x, 0) => {
            let _ = x; // কেবল অক্ষে আছে কিনা বোঝাতে
            "X-অক্ষের ওপর"
        }
        (0, _y) => "Y-অক্ষের ওপর",
        (x, y) if x == y => "y = x কর্ণরেখার ওপর",
        (x, y) if x == -y => "y = -x কর্ণরেখার ওপর",
        (x, y) if x > 0 && y > 0 => "প্রথম চতুর্ভাগ (Quadrant I)",
        _ => "অন্যান্য চতুর্ভাগ",
    }
}

/// Option<i32> মান ভ্যালিডেট করে: জোড়, বিজোড় নাকি নেগেটিভ।
pub fn validate_even_positive(opt: Option<i32>) -> &'static str {
    match opt {
        Some(n) if n > 0 && n % 2 == 0 => "ধনাত্মক জোড় সংখ্যা",
        Some(n) if n > 0 => "ধনাত্মক বিজোড় সংখ্যা",
        Some(_) => "শূন্য বা ঋণাত্মক সংখ্যা",
        None => "কোনো মান নেই",
    }
}

/// OR pattern-এর সাথে guard: `4 | 5 | 6 if is_admin` সব কয়টি সংখ্যাতেই guard খাটায়।
pub fn check_role_tier(tier: u8, is_verified: bool) -> &'static str {
    match tier {
        // এখানে `if is_verified` ১, ২, ৩ তিনটির জন্যই প্রযোজ্য!
        1 | 2 | 3 if is_verified => "Verified Privileged Tier",
        1 | 2 | 3 => "Unverified Privileged Tier",
        _ => "Standard Tier",
    }
}

fn main() {
    println!("(0, 0) => {}", classify_point((0, 0)));
    println!("(5, 5) => {}", classify_point((5, 5)));
    println!("(3, 7) => {}", classify_point((3, 7)));

    println!("Some(12) => {}", validate_even_positive(Some(12)));
    println!("Some(-4) => {}", validate_even_positive(Some(-4)));

    println!("Tier 2 verified=true => {}", check_role_tier(2, true));
    println!("Tier 2 verified=false => {}", check_role_tier(2, false));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_point() {
        assert_eq!(classify_point((0, 0)), "Origin (মূলবিন্দু)");
        assert_eq!(classify_point((4, 4)), "y = x কর্ণরেখার ওপর");
        assert_eq!(classify_point((4, -4)), "y = -x কর্ণরেখার ওপর");
    }

    #[test]
    fn test_validate_even_positive() {
        assert_eq!(validate_even_positive(Some(8)), "ধনাত্মক জোড় সংখ্যা");
        assert_eq!(validate_even_positive(Some(7)), "ধনাত্মক বিজোড় সংখ্যা");
        assert_eq!(validate_even_positive(None), "কোনো মান নেই");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Variable Shadowing নেই: Match guard-এ external variable ব্যবহার করলে pattern-এর
//    ভেতর থেকে bound হওয়া variable তার সাথে compare করা যায় (যেমন `Some(x) if x == target`)।
//    সরাসরি `Some(target)` লিখলে সেটি নতুন local variable তৈরি করে ফেলবে!
// 2. Guard Does Not Move: Match guard-এ condition চেক করার সময় pattern-এর variable-গুলো
//    by-reference borrow হয়, move হয় না।
// 3. Fallback Mandatory: `Some(x) if x > 0` এবং `Some(x) if x <= 0` লিখলেও compiler
//    বুঝতে পারে না যে দুটো মিলে সব `i32` কভার করেছে — তাই একটি unguarded arm লাগবেই।
