//! # 006: `super::` এবং `crate::` Paths (Parent & Root Navigation)
//!
//! এই ফাইলে `super::` (Parent module) এবং `crate::` (Crate root) ব্যবহার করে multi-level module hierarchy
//! নেভিগেট করার কৌশল ও Unit Testing-এ `use super::*;`-এর ভূমিকা দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Deeply nested modules (যেমন `api::v1::handlers::orders`) থেকে common utilities বা
//!   parent state-এ পৌঁছাতে `super::` এবং `crate::` ব্যবহৃত হয়।
//! - `super::` ঠিক ফাইল সিস্টেমের `..` (parent directory)-এর মতো কাজ করে।
//!
//! ## Core Concepts:
//! - `super::` = ১ ধাপ ওপরে যাওয়া (Parent module)। একাধিক `super::super::` ব্যবহার করাও সম্ভব।
//! - `crate::` = সরাসরি Root-এ যাওয়া (যত গভীরেই থাকুন না কেন)।

fn global_server_version() -> &'static str {
    "v2.4.0"
}

mod backend {
    fn db_connection_pool_size() -> usize {
        32
    }

    pub mod services {
        fn service_prefix() -> &'static str {
            "SVC"
        }

        pub mod billing {
            pub fn generate_invoice(order_id: u64) -> String {
                // `super::` -> `services` module
                let prefix = super::service_prefix();

                // `super::super::` -> `backend` module (parent-এর private item access!)
                let pool = super::super::db_connection_pool_size();

                // `crate::` -> crate root-এর function
                let ver = crate::global_server_version();

                format!(
                    "[{}-{}] Invoice for order #{} (pool={}, server={})",
                    prefix, "BILL", order_id, pool, ver
                )
            }
        }
    }
}

/// Private function যা শুধু module-এর ভেতরে বা `tests`-এ `use super::*;` দিয়ে test হবে
fn internal_checksum(data: &[u8]) -> u32 {
    data.iter().map(|&b| b as u32).sum()
}

fn main() {
    let invoice = backend::services::billing::generate_invoice(9001);
    println!("{}", invoice);
    println!("Internal checksum: {}", internal_checksum(b"FAANG"));
}

#[cfg(test)]
mod tests {
    // এখানে `super` হলো মূল crate root, তাই private `internal_checksum` পাওয়া যাচ্ছে!
    use super::*;

    #[test]
    fn test_internal_checksum_via_super() {
        assert_eq!(internal_checksum(b"ABC"), 65 + 66 + 67);
    }

    #[test]
    fn test_nested_super_and_crate_paths() {
        let res = backend::services::billing::generate_invoice(42);
        assert!(res.contains("[SVC-BILL]"));
        assert!(res.contains("pool=32"));
        assert!(res.contains("server=v2.4.0"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. ২-৩ স্তরের বেশি `super::super::super::` লেখা code smell! এতে refactor করলে path ভেঙে যাওয়ার
//    সম্ভাবনা বেশি থাকে। Cross-domain access-এর জন্য `crate::` ব্যবহার করা অনেক পরিষ্কার।
// 2. `super` crate root-এর বাইরে যেতে পারে না! Crate root-এ `super::` লিখলে compile error হবে।
// 3. Nested `mod tests`-এর ভেতর `use super::*;` লেখা Rust-এর standard convention, কারণ এতে
//    parent module-এর private functions-ও সরাসরি unit test করা যায়।
