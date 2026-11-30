//! # Topic: Range Expressions (রেঞ্জ এক্সপ্রেশনসমূহ)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Slice indexing, binary search bounds, `match` pattern matching, এবং iterator
//!   pipeline-এ Range অপরিহার্য।
//! - Half-open (`start..end`) vs Inclusive (`start..=end`) না বুঝলে অফ-বাই-ওয়ান (off-by-one) bug হয়।
//!
//! ## Core Concepts:
//! - `a..b` (`std::ops::Range`): Half-open `[a, b)`, `b` বাদ যায়।
//! - `a..=b` (`std::ops::RangeInclusive`): Closed `[a, b]`, `b` অন্তর্ভুক্ত।
//! - `..b`, `a..`, `..=b`, `..` (`RangeTo`, `RangeFrom`, `RangeToInclusive`, `RangeFull`)
//! - Notice: `Range` `Copy` implement করে না (কারণ iterator হিসেবে mutate হয়); কিন্তু `.clone()` করা যায়।

/// Inclusive range ও pattern matching দিয়ে HTTP status code যাচাই করে।
pub fn categorize_http_status(code: u16) -> &'static str {
    match code {
        100..=199 => "Informational",
        200..=299 => "Success",
        300..=399 => "Redirection",
        400..=499 => "Client Error",
        500..=599 => "Server Error",
        _ => "Unknown Status",
    }
}

/// Slice-এর একটি নিরাপদ window slice বের করে `Range` ব্যবহার করে।
pub fn safe_subslice(data: &[i32], start: usize, end: usize) -> Option<&[i32]> {
    // `.get(start..end)` out-of-bounds হলে panic না করে `None` রিটার্ন করে!
    data.get(start..end)
}

fn main() {
    // 1. Half-open range: 0, 1, 2, 3, 4 (5 অন্তর্ভুক্ত নয়)
    let sum_exclusive: i32 = (0..5).sum();
    println!("0..5 sum = {}", sum_exclusive);

    // 2. Inclusive range: 1, 2, 3, 4, 5 (সবগুলোই অন্তর্ভুক্ত)
    let sum_inclusive: i32 = (1..=5).sum();
    println!("1..=5 sum = {}", sum_inclusive);

    // 3. Character range (ASCII / Unicode scalar values)
    let letters: String = ('a'..='e').collect();
    println!("Char range 'a'..='e': {}", letters);

    // 4. Slice-এ বিভিন্ন Range-এর ব্যবহার
    let arr = [10, 20, 30, 40, 50];
    println!("arr[1..4] = {:?}", &arr[1..4]);   // [20, 30, 40]
    println!("arr[..2] = {:?}", &arr[..2]);     // [10, 20]
    println!("arr[3..] = {:?}", &arr[3..]);     // [40, 50]
    println!("arr[..=2] = {:?}", &arr[..=2]);   // [10, 20, 30]
    println!("safe_subslice(1..10): {:?}", safe_subslice(&arr, 1, 10));

    // 5. `.contains()` method (O(1) চেক)
    let valid_ports = 1024..=65535;
    println!("Is 8080 valid non-privileged port?: {}", valid_ports.contains(&8080));
    println!("HTTP 404 => {}", categorize_http_status(404));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_status_ranges() {
        assert_eq!(categorize_http_status(200), "Success");
        assert_eq!(categorize_http_status(429), "Client Error");
        assert_eq!(categorize_http_status(503), "Server Error");
    }

    #[test]
    fn test_safe_subslice() {
        let a = [1, 2, 3, 4];
        assert_eq!(safe_subslice(&a, 1, 3), Some(&[2, 3][..]));
        assert_eq!(safe_subslice(&a, 2, 10), None);
        assert_eq!(safe_subslice(&a, 3, 1), None); // start > end হলে None
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `0..=255u8` Inclusive Range-এর সুবিধা: `u8`-এর সর্বোচ্চ মান 255, তাই `0..256u8`
//    overflow হয়ে লিখতেই পারবেন না; কিন্তু `0..=255u8` সম্পূর্ণ বৈধ এবং 255 পর্যন্ত চলে!
// 2. Empty Range on `start > end`: `5..3` কোনো error দেয় না, শুধু খালি iterator তৈরি করে।
//    কিন্তু slice indexing `&arr[5..3]` করলে runtime panic হবে! তাই `.get()` ব্যবহার করুন।
// 3. `Range` Copy নয়: একটি `let r = 0..5;` দুইবার `for` লুপে ব্যবহার করতে চাইলে `r.clone()`
//    করুন, কারণ `Range<T>` deliberately `Copy` নয় যাতে দুর্ঘটনাবশত ডুপ্লিকেট iteration না হয়।
