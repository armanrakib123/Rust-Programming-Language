//! # `FnOnce` Trait (`FnOnce(Args) -> Output`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - প্রতিটি ক্লোজার (যেকোনো ধরনেরই হোক) অন্তত `FnOnce` implement করে!
//! - যখন একটি ক্লোজার তার captured কোনো non-`Copy` ভেরিয়েবলের (যেমন `String`, `Vec`, `TcpStream`)
//!   ownership consume করে (drop করে বা রিটার্ন করে), তখন সেই ক্লোজারটিকে সর্বোচ্চ **একবারই**
//!   কল করা যায়—তাই এর trait হলো `FnOnce`!
//! - `std::thread::spawn`, `Option::unwrap_or_else`, `Result::map_err`—সবই `FnOnce` নেয়।
//!
//! Core Concepts:
//! - `FnOnce::call_once(self, args)` — এটি `self` by value নেয়, অর্থাৎ কল করার সাথে সাথেই
//!   ক্লোজারটি নিজেই consume হয়ে যায়!
//! - API Design Golden Rule: যে ফাংশন তার callback-কে সর্বোচ্চ একবারই চালায়, সেটি সবসময়
//!   `FnOnce` নেবে—এতে caller `Fn`, `FnMut`, এবং consuming `FnOnce` সবকিছুই পাস করতে পারবে!
//!
//! Time & Space Complexity:
//! - Zero-cost ownership move; কোনো `.clone()` ছাড়াই resource handoff সম্ভব।

/// Lazy Fallback Pattern (যেমন `Option::unwrap_or_else`):
/// কেবল `opt` যদি `None` হয় তবেই expensive `fallback` ক্লোজারটি চলবে (এবং একবারই চলবে)!
pub fn get_or_build<T, F>(opt: Option<T>, fallback: F) -> T
where
    F: FnOnce() -> T,
{
    match opt {
        Some(val) => val,
        None => fallback(),
    }
}

/// Owned Resource Consuming Handler: একটি `Vec<u8>` buffer-কে consume করে checksum বানায়।
pub fn run_once_with_cleanup<F>(task_name: &str, action: F) -> String
where
    F: FnOnce() -> Vec<u8>,
{
    let payload = action();
    format!("Task '{}' produced {} bytes", task_name, payload.len())
}

fn main() {
    let cached_token: Option<String> = Some(String::from("cached_abc"));
    let preallocated_fallback = String::from("fresh_xyz");

    // যেহেতু `cached_token` হলো `Some`, তাই `fallback` ক্লোজারটি কখনোই execute হবে না!
    // এবং লক্ষ্য করুন ক্লোজারটি `preallocated_fallback`-কে move করে রিটার্ন করে (তাই এটি `FnOnce`)।
    let token = get_or_build(cached_token, move || preallocated_fallback);
    println!("Resolved token: {}", token);

    // Consuming FnOnce উদাহরণ:
    let raw_buffer = vec![1u8, 2, 3, 4];
    let once_closure = move || {
        // `raw_buffer` রিটার্ন (consume) করে দেওয়া হচ্ছে
        let mut buf = raw_buffer;
        buf.push(5);
        buf
    };
    println!("{}", run_once_with_cleanup("upload", once_closure));
    // এখানে `once_closure()` দ্বিতীয়বার কল করলে Compile Error হবে ("use of moved value")!
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lazy_fallback_not_called_when_some() {
        let mut called = false;
        let val = get_or_build(Some(42), || {
            called = true;
            0
        });
        assert_eq!(val, 42);
        assert!(!called); // `Some` থাকলে fallback চালানো হয়নি!
    }

    #[test]
    fn test_fn_once_consumes_captured_vec() {
        let v = vec![10u8, 20u8];
        let summary = run_once_with_cleanup("test", || v);
        assert_eq!(summary, "Task 'test' produced 2 bytes");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `unwrap_or(expensive())` vs `unwrap_or_else(|| expensive())`:
//    `unwrap_or` সবসময় argument-কে eagerly evaluate করে (Even when `Some`!)।
//    তাই allocation বা I/O হলে সবসময় `unwrap_or_else` (`FnOnce`) ব্যবহার করুন!
// 2. `Box<dyn FnOnce()>` Legacy Note: পুরোনো Rust-এ `Box<dyn FnOnce()>` কল করা যেত না
//    (`FnBox` লাগতো), কিন্তু Rust 1.35+ থেকে `Box<dyn FnOnce()>` সরাসরি কল করা যায়!
