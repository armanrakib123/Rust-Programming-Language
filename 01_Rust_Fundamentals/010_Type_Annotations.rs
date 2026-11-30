//! # 010: Type Annotations (টাইপ অ্যানোটেশন ও অ্যাম্বিগুইটি সমাধান)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Rust একটি Statically Typed ভাষা—কম্পাইল-টাইমে প্রতিটি ভেরিয়েবলের টাইপ জানা থাকা আবশ্যক।
//! বেশিরভাগ ক্ষেত্রে Type Inference কাজ করলেও, ফাংশন সিগনেচার, `const`/`static`,
//! `parse()`, এবং `.collect()`-এর মতো জেনেরিক জায়গায় স্পষ্ট Type Annotation বা
//! **Turbofish (`::<T>`)** ব্যবহার করতে হয়।
//!
//! ## Where Type Annotations are Mandatory
//! 1. ফাংশনের প্যারামিটার এবং রিটার্ন টাইপ।
//! 2. `const` এবং `static` ডিক্লারেশন।
//! 3. যখন কম্পাইলার একাধিক সম্ভাব্য টাইপের মধ্যে সিদ্ধান্ত নিতে পারে না (যেমন `.parse()` বা `.collect()`)।

use std::collections::BTreeSet;

/// স্পষ্ট ফাংশন সিগনেচার: ডকুমেন্টেশন ও API কন্ট্রাক্ট হিসেবে কাজ করে।
fn parse_unique_ports(csv: &str) -> Result<BTreeSet<u16>, std::num::ParseIntError> {
    // এখানে `collect::<Result<BTreeSet<u16>, _>>()` ব্যবহার করে Turbofish দিয়ে
    // টার্গেট কালেকশন টাইপ বলে দেওয়া হয়েছে!
    csv.split(',')
        .map(|s| s.trim().parse::<u16>())
        .collect()
}

fn main() {
    // 1. Variable type annotation
    let explicit_int: i64 = 42;
    let explicit_float: f32 = 3.5;
    println!("explicit_int={}, explicit_float={}", explicit_int, explicit_float);

    // 2. Type annotation vs Turbofish (`::<T>`)
    let via_var_type: u32 = "1024".parse().expect("valid u32");
    let via_turbofish = "2048".parse::<u32>().expect("valid u32");
    println!("Parsed ports: {}, {}", via_var_type, via_turbofish);

    // 3. Collection target annotation
    let ports = parse_unique_ports("80, 443, 8080, 443").expect("valid ports");
    println!("Unique sorted ports: {:?}", ports);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_unique_ports_deduplicates_and_sorts() {
        let set = parse_unique_ports("443, 80, 443, 22").unwrap();
        let vec: Vec<u16> = set.into_iter().collect();
        assert_eq!(vec, vec![22, 80, 443]);
    }

    #[test]
    fn test_parse_unique_ports_rejects_invalid() {
        assert!(parse_unique_ports("80, 99999").is_err()); // 99999 > u16::MAX
        assert!(parse_unique_ports("80, http").is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Turbofish `::<>` Syntax: যখন এক্সপ্রেশনের মাঝখানেই টাইপ স্পষ্ট করতে চান (অস্থায়ী ভেরিয়েবল
//    ছাড়া), তখন `iter.collect::<Vec<_>>()` লিখুন—এতে কোড আরও সংক্ষিপ্ত ও ক্লিন হয়।
// 2. `_` Placeholder: `Vec<_>` লিখলে কম্পাইলার `Vec`-এর ভেতরের এলিমেন্ট টাইপ ইনফার করে নেয়,
//    ফলে পুরো জেনেরিক টাইপ হাতে লিখতে হয় না।
// 3. Readability Rule: ফাংশন সিগনেচারে Rust ইচ্ছাকৃতভাবে type inference দেয় না যাতে
//    পাবলিক API-এর চুক্তি (contract) পরিবর্তন হয়ে অজান্তেই কল-সাইট ভেঙে না যায়।
