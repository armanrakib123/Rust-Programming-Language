//! # 016: Rust Debugging Basics (রাস্ট ডিবাগিং টেকনিক ও টুলস)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! প্রোডাকশন সার্ভিসে প্রিন্ট-ডিবাগিং যথেষ্ট নয়। `dbg!()`, `RUST_BACKTRACE=full`,
//! LLDB/GDB ব্রেকপয়েন্ট, এবং `#[derive(Debug)]` ব্যবহার করে দ্রুত root cause খুঁজে বের করা
//! প্রতিটি সিনিয়র ইঞ্জিনিয়ারের অপরিহার্য দক্ষতা।
//!
//! ## Exact CLI Commands & `.vscode/launch.json`
//! ```bash
//! RUST_BACKTRACE=1 cargo run        # সংক্ষিপ্ত panic stack trace
//! RUST_BACKTRACE=full cargo test    # পূর্ণাঙ্গ stack trace (লাইন নম্বরসহ)
//! rust-lldb target/debug/my_app     # macOS/Linux LLDB ডিবাগার
//! rust-gdb target/debug/my_app      # Linux GDB ডিবাগার
//! ```

/// কাস্টম `Debug` ইমপ্লিমেন্টেশন: প্রোডাকশনে সংবেদনশীল ডেটা (যেমন API Key/Password)
/// লগ বা ডিবাগ আউটপুটে লুকিয়ে রাখার (`[REDACTED]`) FAANG স্ট্যান্ডার্ড প্যাটার্ন।
struct ApiCredentials {
    client_id: String,
    secret_token: String,
}

impl std::fmt::Debug for ApiCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Security: কখনোই secret_token সরাসরি প্রিন্ট করবেন না!
        f.debug_struct("ApiCredentials")
            .field("client_id", &self.client_id)
            .field("secret_token", &"[REDACTED]")
            .finish()
    }
}

/// `dbg!` ম্যাক্রো ব্যবহার করে ভ্যালু ও এক্সপ্রেশন ইনস্পেক্ট করা।
/// লক্ষ্য করুন: `dbg!(expr)` ভ্যালুর ownership নেয় এবং আবার সেটি রিটার্ন করে!
fn calculate_retry_backoff_ms(attempt: u32) -> u64 {
    let base: u64 = 100;
    // `dbg!` ফাইল নাম, লাইন নম্বর ও এক্সপ্রেশনের মান stderr-এ প্রিন্ট করে
    let clamped = attempt.min(6);
    base * (1_u64 << clamped)
}

/// `debug_assert!` বনাম `assert!`:
/// `debug_assert!` শুধু dev/test প্রোফাইলে চলে; `--release` মোডে এটি compile-out হয়ে যায় (Zero overhead)।
fn binary_search_sorted(slice: &[i32], target: i32) -> Option<usize> {
    debug_assert!(slice.windows(2).all(|w| w[0] <= w[1]), "Input slice must be sorted!");
    slice.binary_search(&target).ok()
}

fn main() {
    let creds = ApiCredentials {
        client_id: String::from("svc-checkout-01"),
        secret_token: String::from("super_secret_key_12345"),
    };
    println!("Safe debug log: {:?}", creds);

    // `dbg!` এক্সপ্রেশনের ভেতরেও ইনলাইন ব্যবহার করা যায়
    let delay = dbg!(calculate_retry_backoff_ms(3));
    println!("Retry delay: {} ms", delay);

    let sorted = [2, 5, 8, 12, 19];
    println!("Found 12 at index: {:?}", binary_search_sorted(&sorted, 12));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redacted_debug_output() {
        let creds = ApiCredentials {
            client_id: String::from("id-1"),
            secret_token: String::from("top-secret-xyz"),
        };
        let formatted = format!("{:?}", creds);
        assert!(formatted.contains("id-1"));
        assert!(formatted.contains("[REDACTED]"));
        assert!(!formatted.contains("top-secret-xyz"));
    }

    #[test]
    fn test_backoff_capped_at_attempt_6() {
        assert_eq!(calculate_retry_backoff_ms(0), 100);
        assert_eq!(calculate_retry_backoff_ms(6), 6400);
        assert_eq!(calculate_retry_backoff_ms(20), 6400);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Security Pitfall: স্ট্রাক্টে অন্ধভাবে `#[derive(Debug)]` বসালে লগে PII বা JWT/API key
//    ফাঁস হতে পারে। প্রোডাকশনে `secrecy` ক্রেট বা ম্যানুয়াল `fmt::Debug` ব্যবহার করুন।
// 2. `dbg!` vs `println!`: `dbg!` stderr-এ লেখে এবং `#[warn]` হিসেবে প্রোডাকশন কোডে থাকা উচিত নয়।
// 3. `debug_assert!` খুব ব্যয়বহুল invariant check-এর (যেমন O(n) sorted check) জন্য আদর্শ,
//    কারণ release build-এ এটি পারফরম্যান্সে কোনো প্রভাব ফেলে না।
