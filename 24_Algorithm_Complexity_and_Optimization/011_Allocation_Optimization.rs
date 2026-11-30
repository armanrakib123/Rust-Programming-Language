//! # 011: Allocation Optimization (বিনামূল্যে বা ন্যূনতম হিপ অ্যালোকেশনে প্রসেসিং)
//!
//! ## Core Techniques:
//! 1. `Vec::with_capacity` / `String::with_capacity`
//! 2. `clear()` করে buffer reuse করা (`while reader.read_line(&mut buf)`)
//! 3. `#[derive(Clone)]` অন্ধভাবে কল না করে `&[T]` বা `Cow<'a, T>` ব্যবহার করা

pub fn count_tokens_no_alloc(text: &str) -> usize {
    // split_whitespace() কেবল &str slice iterator দেয় — ০টি Heap allocation!
    text.split_whitespace().filter(|w| w.len() >= 3).count()
}

pub fn join_upper_single_alloc(words: &[&str]) -> String {
    let total_len: usize = words.iter().map(|w| w.len()).sum::<usize>() + words.len();
    let mut out = String::with_capacity(total_len);
    for (i, w) in words.iter().enumerate() {
        if i > 0 {
            out.push('-');
        }
        for c in w.chars() {
            for uc in c.to_uppercase() {
                out.push(uc);
            }
        }
    }
    out
}

fn main() {
    println!("Tokens >= 3 chars: {}", count_tokens_no_alloc("hi google rust engineers"));
    println!("Single alloc join: {}", join_upper_single_alloc(&["faang", "rust", "prep"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alloc_optimization() {
        assert_eq!(count_tokens_no_alloc("a bb ccc dddd"), 2);
        assert_eq!(join_upper_single_alloc(&["ab", "cd"]), "AB-CD");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `std::mem::take(&mut vec)` বা `std::mem::replace` ব্যবহার করে `clone()` ছাড়াই mutable
//    স্ট্রাক্ট থেকে vector-এর ownership বের করে নেওয়া যায়!
