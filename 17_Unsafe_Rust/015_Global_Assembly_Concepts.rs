//! # Global Assembly Concepts (ইনলাইন অ্যাসেম্বলি কনসেপ্ট)
//! 
//! এই মডিউলে আমরা রাস্টের `std::arch::asm!` ম্যাক্রো এবং লো-লেভেল অ্যাসেম্বলি ইন্টিগ্রেশন নিয়ে আলোচনা করব।
//! 
//! ## Core Concepts:
//! - রাস্টে `unsafe { asm!(...) }` ব্লক ব্যবহার করে ডিরেক্ট সিপিইউ ইন্সট্রাকশন চালানো যায়।
//! - এটি অপারেটিং সিস্টেম কার্নেল ডেভেলপমেন্ট, এম্বেডেড সিস্টেম এবং হাই-পারফরম্যান্স ক্রিপ্টোগ্রাফিতে ব্যবহৃত হয়।

fn demonstrate_inline_assembly() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        let x: u64;
        let y: u64 = 10;
        let z: u64 = 20;

        // SAFETY: x86_64 assembly instructions `add` are valid and safe in this context.
        unsafe {
            std::arch::asm!(
                "mov {}, {}",
                in(reg) y,
                out(reg) x,
            );
        }
        println!("Assembly mov result: {}", x);
    }

    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        println!("Inline assembly demo skipped for non-x86 architecture.");
    }
}

fn main() {
    println!("=== Global Assembly Concepts Demo ===");
    demonstrate_inline_assembly();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asm_concept() {
        // Basic smoke test
        assert!(true);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: রেজিস্টার ক্ল্যাবারিং (Register clobbering) হ্যান্ডেল না করলে কম্পাইলার বা সিপিইউ স্টেট করাপ্ট হতে পারে।
// 2. Interview Q: "Why use `asm!` in Rust?"
//    Ans: পারফরম্যান্স ক্রিটিক্যাল অপ্টিমাইজেশন এবং হার্ডওয়্যার স্পেসিফিক রেজিস্টার কন্ট্রোলের জন্য।
