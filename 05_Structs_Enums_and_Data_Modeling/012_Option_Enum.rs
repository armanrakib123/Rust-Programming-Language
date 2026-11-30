//! # 012: `Option<T>` Enum (নাল-সেফটি ও অপশনাল ভ্যালু হ্যান্ডলিং)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Tony Hoare (যিনি `null` reference আবিষ্কার করেছিলেন) এটিকে তাঁর **"Billion-Dollar Mistake"**
//! বলেছেন! C, Java, Go বা Python-এ যেকোনো pointer/reference `null`/`nil`/`None` হতে পারে, যা
//! runtime-এ `NullPointerException` বা `Segfault` ঘটায়। Rust-এ `null` নেই—তার বদলে আছে `Option<T>`!
//!
//! ## Core Concepts:
//! - `enum Option<T> { None, Some(T) }` — Type system-ই আপনাকে বাধ্য করে `None` কেস হ্যান্ডেল করতে!
//! - **Combinators** (`.map()`, `.and_then()`, `.unwrap_or_else()`, `.ok_or()`): অপ্রয়োজনীয়
//!   `match` nesting কমিয়ে পরিষ্কার functional pipeline তৈরি করে।
//! - **Pitfall**: Production কোডে কখনোই অন্ধভাবে `.unwrap()` করবেন না—এতে সার্ভার panic করে crash করবে!

#[derive(Debug, PartialEq)]
struct UserRecord {
    id: u64,
    email: Option<String>,
    nickname: Option<String>,
}

/// Functional combinators (`and_then`, `map`, `unwrap_or`) দিয়ে Option চেইনিং।
fn get_display_domain(user: &UserRecord) -> Option<&str> {
    user.email
        .as_deref() // Option<String> -> Option<&str> (ownership না নিয়ে)
        .and_then(|mail| mail.split_once('@'))
        .map(|(_local, domain)| domain)
}

/// Option থেকে Result-এ রূপান্তর (`ok_or_else`) যাতে `?` অপারেটর ব্যবহার করা যায়।
fn resolve_display_name(user: &UserRecord) -> Result<&str, String> {
    user.nickname
        .as_deref()
        .or(user.email.as_deref())
        .ok_or_else(|| format!("User #{} has neither nickname nor email", user.id))
}

/// `.take()` ব্যবহার করে `Option<T>` থেকে ভেতরের value বের করে সেখানে `None` বসানো (struct move না করে)।
fn extract_nickname(user: &mut UserRecord) -> Option<String> {
    user.nickname.take()
}

fn main() {
    println!("=== 012: Option<T> Enum ===");
    let mut alice = UserRecord {
        id: 1,
        email: Some(String::from("alice@google.com")),
        nickname: Some(String::from("ali")),
    };

    println!("Domain: {:?}", get_display_domain(&alice));
    println!("Display name: {:?}", resolve_display_name(&alice));

    let taken = extract_nickname(&mut alice);
    println!("Taken nickname: {:?}, Remaining in struct: {:?}", taken, alice.nickname);
    println!("Fallback display name: {:?}", resolve_display_name(&alice));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_option_combinators() {
        let u = UserRecord {
            id: 7,
            email: Some("dev@faang.io".into()),
            nickname: None,
        };
        assert_eq!(get_display_domain(&u), Some("faang.io"));
        assert_eq!(resolve_display_name(&u), Ok("dev@faang.io"));
    }

    #[test]
    fn test_missing_all_fields() {
        let u = UserRecord {
            id: 99,
            email: None,
            nickname: None,
        };
        assert_eq!(get_display_domain(&u), None);
        assert!(resolve_display_name(&u).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `.unwrap_or(expensive_fn())` vs `.unwrap_or_else(|| expensive_fn())`:
//    `.unwrap_or(...)` eager—অর্থাৎ `Some` হলেও `expensive_fn()` রান হবে! তাই function call বা
//    allocation থাকলে সর্বদা lazy `.unwrap_or_else(...)` ব্যবহার করুন।
// 2. `.as_ref()` এবং `.as_deref()`: যখন `&Option<String>` থাকে তখন ভেতরের value clone না করে
//    `Option<&str>` পেতে `.as_deref()` সবচেয়ে পরিষ্কার উপায়।
// 3. `Option::take()` linked list ও state-machine-এ `&mut self` থেকে ownership সরাতে দারুণ কাজে লাগে।
