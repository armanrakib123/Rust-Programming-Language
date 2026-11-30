//! # 016: Higher-Ranked Trait Bounds (HRTB - `for<'a>`)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! ধরুন আপনি এমন একটি ফাংশন লিখছেন যা একটি callback গ্রহণ করে, এবং ফাংশনের **ভেতরে তৈরি হওয়া**
//! local string-এর reference সেই callback-এ পাঠাতে চান।
//! যদি ফাংশনের সিগনেচারে `F: Fn(&'a str)` লেখেন, তবে `'a` caller-এর scope থেকে নির্ধারিত হবে—
//! ফলে ফাংশনের ভেতরের local variable-এর চেয়ে `'a` বড় হয়ে যাবে এবং compile হবে না!
//! এই সমস্যার সমাধানই হলো **HRTB (`for<'a>`)**, যার মানে "যেকোনো lifetime `'a`-এর জন্য"।
//!
//! ## Core Concepts:
//! - `for<'a> Fn(&'a str) -> &'a str`: এর অর্থ callback-টি caller-নির্ধারিত কোনো একক `'a` নয়,
//!   বরং *যেকোনো* অস্থায়ী lifetime `'a` গ্রহণ করতে সক্ষম!
//! - বাস্তবে `Fn(&str) -> &str` লিখলে Rust compiler স্বয়ংক্রিয়ভাবে এটিকে `for<'a> Fn(&'a str) -> &'a str`
//!   হিসেবে ধরে নেয় (elision), তবে trait bound বা generic struct-এ `for<'a>` লিখতে হয়।

/// একটি Generic Middleware যা যেকোনো `Inspector` closure বা trait গ্রহণ করে।
/// `for<'a>` থাকার কারণে `process_local_buffer` তার নিজের stack-এ তৈরি `String`-এর reference
/// `inspector`-এ পাস করতে পারে!
fn process_local_buffer<F>(inspector: F) -> usize
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let local_data = String::from("  secret_payload_42  "); // এই ফাংশনের ভেতরের local data!
    let sliced = inspector(&local_data);
    sliced.len()
}

/// কাস্টম ট্রেইট যেখানে HRTB ব্যবহার অপরিহার্য।
trait LineFilter {
    fn filter_line<'a>(&self, line: &'a str) -> Option<&'a str>;
}

struct NonEmptyTrimFilter;

impl LineFilter for NonEmptyTrimFilter {
    fn filter_line<'a>(&self, line: &'a str) -> Option<&'a str> {
        let t = line.trim();
        if t.is_empty() { None } else { Some(t) }
    }
}

/// Trait bound-এ `for<'a>` ব্যবহার করে যেকোনো অস্থায়ী reference-এ trait ব্যবহার করা।
fn apply_to_generated<T>(processor: &T) -> Vec<String>
where
    T: for<'a> Fn(&'a str) -> Option<&'a str>,
{
    let mut results = Vec::new();
    for i in 0..3 {
        let temp = format!("  item_{}  ", i); // প্রতি iteration-এ নতুন lifetime!
        if let Some(cleaned) = processor(&temp) {
            results.push(cleaned.to_string());
        }
    }
    results
}

fn main() {
    println!("=== 016: Higher-Ranked Trait Bounds (HRTB) ===");

    let len = process_local_buffer(|s| s.trim());
    println!("Processed trimmed length: {}", len);

    let filter = NonEmptyTrimFilter;
    let items = apply_to_generated(&|line| filter.filter_line(line));
    println!("HRTB generated & filtered items: {:?}", items);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hrtb_local_buffer() {
        assert_eq!(process_local_buffer(|s| s.trim()), 17);
        assert_eq!(process_local_buffer(|s| &s[0..2]), 2);
    }

    #[test]
    fn test_hrtb_loop_temporaries() {
        let out = apply_to_generated(&|s| {
            let t = s.trim();
            if t.contains("1") { None } else { Some(t) }
        });
        assert_eq!(out, vec!["item_0", "item_2"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Staff-level Rust Interview Question: "`fn foo<'a, F: Fn(&'a str)>(f: F)` এবং
//    `fn foo<F: for<'a> Fn(&'a str)>(f: F)`-এর মধ্যে পার্থক্য কী?"
//    উত্তর: প্রথমটিতে `'a` caller নির্ধারণ করে (যা `foo`-এর পুরো body-র চেয়ে বড়), ফলে `foo`-এর ভেতরের
//    local variable `&local` পাস করা যায় না। দ্বিতীয়টিতে (HRTB) `F` যেকোনো lifetime-এর জন্য কাজ করে,
//    তাই ভেতরের local variable ও loop temporary নিরাপদে পাস করা যায়!
// 2. `serde::DeserializeOwned` আসলে `for<'de> Deserialize<'de>`-এর একটি shorthand!
