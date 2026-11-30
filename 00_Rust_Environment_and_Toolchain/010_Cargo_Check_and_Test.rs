//! # 010: Cargo Check and Test (কার্গো চেক এবং টেস্ট স্যুইট)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! বিশাল কোডবেসে প্রতিটা এডিটের পর কোডজেন/লিঙ্কিং (`cargo build`) করা সময়সাপেক্ষ।
//! `cargo check` মেশিন কোড তৈরি না করেই type check ও borrow check সম্পন্ন করে, যা
//! ডেভেলপার প্রোডাক্টিভিটি বহুগুণ বাড়ায়। আর `cargo test` ইউনিট, ইন্টিগ্রেশন এবং ডক-টেস্ট চালায়।
//!
//! ## Exact CLI Commands
//! ```bash
//! cargo check                         # দ্রুত syntax, type এবং borrow check
//! cargo check --all-targets           # test, bench, example সবগুলো চেক করা
//! cargo test                          # সব unit + integration + doc tests চালানো
//! cargo test test_name -- --nocapture # নির্দিষ্ট টেস্ট চালানো ও `println!` আউটপুট দেখা
//! cargo test -- --ignored             # ব্যয়বহুল (`#[ignore]`) টেস্ট চালানো
//! ```

/// টেস্ট ক্যাটাগরি ও তাদের এক্সিকিউশন বৈশিষ্ট্য।
#[derive(Debug, PartialEq, Eq)]
enum TestLayer {
    Unit,        // `src/`-এর ভেতরে `#[cfg(test)] mod tests` (private ফাংশন টেস্ট করতে পারে)
    Integration, // `tests/*.rs` ফাইল (শুধু public API টেস্ট করে)
    DocTest,     // `///` ডক কমেন্টের ভেতরের কোড ব্লক (ডকুমেন্টেশন কখনো পুরোনো হয় না!)
}

/// একটি ইনভয়েস ডিসকাউন্ট ক্যালকুলেটর (টেস্টেবিলিটি ডেমো)।
///
/// # উদাহরণ (DocTest-এর মতো ফরম্যাট)
/// `apply_discount(1000, 10)` রিটার্ন করে `Ok(900)`।
fn apply_discount(price_cents: u64, percent: u8) -> Result<u64, &'static str> {
    if percent > 100 {
        return Err("Discount percentage cannot exceed 100");
    }
    let discount = (price_cents * u64::from(percent)) / 100;
    Ok(price_cents - discount)
}

fn describe_layer(layer: TestLayer) -> &'static str {
    match layer {
        TestLayer::Unit => "Fast, isolated, tests private & public items via #[cfg(test)]",
        TestLayer::Integration => "Compiled as external crate in tests/, tests public API only",
        TestLayer::DocTest => "Extracts and runs code fences from /// doc comments",
    }
}

fn main() {
    println!("Unit: {}", describe_layer(TestLayer::Unit));
    println!("Integration: {}", describe_layer(TestLayer::Integration));
    println!("DocTest: {}", describe_layer(TestLayer::DocTest));
    println!("Discounted price: {:?}", apply_discount(2500, 20));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_discounts() {
        assert_eq!(apply_discount(1000, 0), Ok(1000));
        assert_eq!(apply_discount(1000, 25), Ok(750));
        assert_eq!(apply_discount(1000, 100), Ok(0));
    }

    #[test]
    fn test_invalid_discount_returns_err() {
        assert!(apply_discount(500, 101).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `cargo check` vs `cargo build`: `rust-analyzer` ব্যাকগ্রাউন্ডে `cargo check` চালায় কারণ
//    এটি LLVM codegen ও linking স্কিপ করে প্রায় ৩x-৫x দ্রুত ফিডব্যাক দেয়।
// 2. DocTests: Google-এ কোড ও ডকুমেন্টেশন sync রাখতে doc tests দারুণ ভূমিকা রাখে—API বদলালে
//    ডক কমেন্টের উদাহরণও compile error দেয়!
// 3. `#[cfg(test)]`: এই অ্যাট্রিবিউট ছাড়া টেস্ট মডিউল লিখলে তা release বাইনারিতেও কম্পাইল হয়ে যাবে।
