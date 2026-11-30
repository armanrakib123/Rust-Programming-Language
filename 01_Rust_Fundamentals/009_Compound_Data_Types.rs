//! # 009: Compound Data Types (কম্পাউন্ড ডেটা টাইপ: Tuple ও Array)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Rust-এর দুটি প্রিমিটিভ কম্পাউন্ড টাইপ—**Tuple** (ভিন্ন টাইপের স্থির-দৈর্ঘ্যের সমষ্টি) এবং
//! **Array** (একই টাইপের স্থির-দৈর্ঘ্যের সমষ্টি)—উভয়ই **Heap ছাড়া সরাসরি Stack-এ** সংরক্ষিত হয়!
//! Cache locality ও zero-allocation পারফরম্যান্সের জন্য এদের ব্যবহার জানা জরুরি।
//!
//! ## Comparison: Tuple vs Array
//! - **Tuple** `(i32, f64, bool)`: Heterogenous (ভিন্ন টাইপ), fixed length, অ্যাক্সেস `tup.0` বা destructuring।
//! - **Array** `[i32; 5]`: Homogenous (একই টাইপ), fixed length (`usize` ইনডেক্সিং), bounds-checked!

/// Tuple-এর মাধ্যমে একই সাথে একাধিক ফলাফল রিটার্ন ও Destructuring।
fn div_rem(dividend: i64, divisor: i64) -> Option<(i64, i64)> {
    if divisor == 0 {
        return None;
    }
    Some((dividend / divisor, dividend % divisor))
}

/// Fixed-size stack array ব্যবহার করে মাসিক HTTP স্ট্যাটাস বাকেট গণনা।
fn count_status_buckets(codes: &[u16]) -> [usize; 4] {
    // [2xx, 3xx, 4xx, 5xx] — Stack-এ 4 * sizeof(usize) বাইট অ্যালোকেটেড, zero heap allocation!
    let mut buckets = [0usize; 4];
    for &code in codes {
        match code {
            200..=299 => buckets[0] += 1,
            300..=399 => buckets[1] += 1,
            400..=499 => buckets[2] += 1,
            500..=599 => buckets[3] += 1,
            _ => {}
        }
    }
    buckets
}

fn main() {
    // 1. Tuple ও Destructuring
    let server_endpoint: (&str, u16, bool) = ("10.0.0.12", 443, true);
    let (host, port, tls_enabled) = server_endpoint;
    println!("Endpoint: {}:{} (TLS={})", host, port, tls_enabled);

    // 2. Unit type `()`: খালি tuple, যার সাইজ `0 bytes`!
    let unit: () = ();
    println!("Size of unit (): {} bytes", std::mem::size_of_val(&unit));

    // 3. Array (`[T; N]`): টাইপের অংশই হলো দৈর্ঘ্য `N`
    let status_codes = [200, 201, 404, 500, 200, 301];
    let buckets = count_status_buckets(&status_codes);
    println!("Buckets [2xx, 3xx, 4xx, 5xx]: {:?}", buckets);

    if let Some((q, r)) = div_rem(17, 5) {
        println!("17 / 5 -> quotient={}, remainder={}", q, r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_div_rem() {
        assert_eq!(div_rem(20, 6), Some((3, 2)));
        assert_eq!(div_rem(20, 0), None);
    }

    #[test]
    fn test_status_buckets() {
        let codes = [200, 204, 400, 404, 503, 999];
        assert_eq!(count_status_buckets(&codes), [2, 0, 2, 1]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Bounds Checking Safety: C/C++-এ অ্যারের বাইরে অ্যাক্সেস করলে Buffer Overflow (UB) হয়।
//    Rust-এ `[i]` ইনডেক্সিং করলে রানটাইমে bounds check হয় এবং সীমা ছাড়ালে নিরাপদে `panic` করে;
//    আর `.get(i)` ব্যবহার করলে `Option<&T>` রিটার্ন করে (প্যানিক ছাড়াই)।
// 2. Unit Type `()`: যে ফাংশন কিছু রিটার্ন করে না, সেটি আসলে `()` (0-byte ZST) রিটার্ন করে।
//    `Result<(), Error>`-এ `()` খুব ব্যবহৃত হয়।
// 3. Stack Overflow Pitfall: খুব বড় অ্যারে (যেমন `[u8; 10_000_000]`) সরাসরি Stack-এ বানালে
//    stack overflow হতে পারে; তখন `vec![0u8; 10_000_000]` (Heap) ব্যবহার করতে হয়।
