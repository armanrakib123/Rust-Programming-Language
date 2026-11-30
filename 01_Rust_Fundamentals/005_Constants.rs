//! # 005: Constants in Rust (কনস্ট্যান্টস এবং কম্পাইল-টাইম ইভ্যালুয়েশন)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! `const` ভ্যালুগুলো প্রোগ্রাম রান হওয়ার আগেই **Compile-time**-এ গণনা হয়ে সরাসরি
//! বাইনারির মেশিন কোডে ইনলাইন হয়ে যায়। এর কোনো নির্দিষ্ট Runtime memory address নেই
//! এবং Zero runtime cost দেয়! পাশাপাশি `const fn` দিয়ে কম্পাইল-টাইমেই জটিল টেবিল
//! বা কনফিগারেশন তৈরি করা যায়।
//!
//! ## `const` Rules
//! 1. সর্বদা স্পষ্ট Type Annotation (`: u32`) দিতে হয় (`const X = 5;` অবৈধ)।
//! 2. `mut` ব্যবহার করা যায় না (`const` সবসময় immutable)।
//! 3. কনভেনশন হলো `SCREAMING_SNAKE_CASE`।
//! 4. শুধু constant expression (`const fn` বা লিটারেল) দিয়ে ইনিশিয়ালাইজ করা যায়;
//!    Heap allocation (`Vec::new()` তে আইটেম পুশ করা বা `String::from`) এখানে চলে না।

const SECONDS_PER_MINUTE: u64 = 60;
const MINUTES_PER_HOUR: u64 = 60;
const SECONDS_PER_HOUR: u64 = SECONDS_PER_MINUTE * MINUTES_PER_HOUR;

/// `const fn` কম্পাইল-টাইমে এবং রানটাইমে উভয় জায়গাতেই চলতে পারে!
const fn kb_to_bytes(kb: usize) -> usize {
    kb * 1024
}

/// কম্পাইল-টাইমে গণনা করা বাফার সাইজ (Zero runtime computation!)
const DEFAULT_BUFFER_BYTES: usize = kb_to_bytes(64);

/// `const` জেনেরিক্সের মতোই অ্যারে সাইজেও ব্যবহৃত হয়।
fn create_zeroed_frame() -> [u8; kb_to_bytes(1)] {
    [0; 1024]
}

fn main() {
    println!("Seconds in 1 hour: {}", SECONDS_PER_HOUR);
    println!("Default buffer size: {} bytes", DEFAULT_BUFFER_BYTES);

    // লোকাল স্কোপের ভেতরেও `const` ডিফাইন করা যায়
    const MAX_RETRIES: u8 = 3;
    println!("Max retries: {}", MAX_RETRIES);

    let frame = create_zeroed_frame();
    println!("Frame length: {}", frame.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_time_constants() {
        assert_eq!(SECONDS_PER_HOUR, 3600);
        assert_eq!(DEFAULT_BUFFER_BYTES, 65_536);
        // `const` ব্লক কম্পাইল-টাইম অ্যাসার্শন নিশ্চিত করে
        const _: () = assert!(DEFAULT_BUFFER_BYTES == 64 * 1024);
    }

    #[test]
    fn test_zeroed_frame_size() {
        let f = create_zeroed_frame();
        assert_eq!(f.len(), 1024);
        assert!(f.iter().all(|&b| b == 0));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `const` vs `static`: `const` প্রতিটি ব্যবহারের জায়গায় inline কপি হয় (কোনো ফিক্সড মেমোরি
//    অ্যাড্রেস নেই); অপরদিকে `static` বাইনারির ডেটা সেগমেন্টে একটি একক মেমোরি অ্যাড্রেসে থাকে।
// 2. Compile-time Lookup Tables: বড় এম্বেডেড বা নেটওয়ার্কিং কোডে (যেমন CRC32 টেবিল)
//    `const fn` দিয়ে কম্পাইল-টাইমে লুকআপ টেবিল তৈরি করলে startup latency শূন্য হয়।
// 3. Pitfall: `const` এর ভেতর `format!()` বা `env::var()` কল করা যায় না কারণ সেগুলো রানটাইম কাজ।
