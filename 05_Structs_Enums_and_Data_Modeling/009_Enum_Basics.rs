//! # 009: Enum Basics (ইনাম-এর মূল ভিত্তি ও Algebraic Data Types)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! C/C++ বা Java-র `enum` মূলত কেবল integer constants-এর তালিকা। কিন্তু Rust-এর `enum` হলো
//! **Algebraic Data Type (Sum Type / Tagged Union)**—যা বলে "এই ডেটাটি ঠিক এই কয়টি বৈধ অবস্থার
//! একটি হতে পারে, এবং অন্য কোনো অবস্থা অসম্ভব (Make illegal states unrepresentable)"।
//!
//! ## Core Concepts:
//! - প্রতিটি variant-এর সাথে optional explicit discriminant (`u8`, `i32` via `#[repr(...)]`) থাকতে পারে।
//! - **Exhaustiveness Checking**: `match` করার সময় সবগুলো variant handle করতেই হবে; নইলে compile error!
//! - কোনো `null` না থাকায় `enum` দিয়ে state machine ও protocol codes নিরাপদে মডেল করা যায়।

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)] // Explicit C-like discriminant representation (যেমন HTTP/Network status codes)
enum HttpStatus {
    Ok = 200,
    Created = 201,
    BadRequest = 400,
    Unauthorized = 401,
    NotFound = 404,
    InternalError = 500,
}

impl HttpStatus {
    fn is_success(self) -> bool {
        matches!(self, HttpStatus::Ok | HttpStatus::Created)
    }

    fn code(self) -> u16 {
        self as u16 // `#[repr(u16)]` এবং field-less enum হওয়ায় `as u16` বৈধ
    }

    fn description(self) -> &'static str {
        match self {
            HttpStatus::Ok => "OK",
            HttpStatus::Created => "Created",
            HttpStatus::BadRequest => "Bad Request",
            HttpStatus::Unauthorized => "Unauthorized",
            HttpStatus::NotFound => "Not Found",
            HttpStatus::InternalError => "Internal Server Error",
        }
    }
}

fn main() {
    println!("=== 009: Enum Basics ===");
    let statuses = [
        HttpStatus::Ok,
        HttpStatus::NotFound,
        HttpStatus::InternalError,
    ];

    for st in statuses {
        println!(
            "Status {} ({}) -> Success? {}",
            st.code(),
            st.description(),
            st.is_success()
        );
    }

    println!(
        "Size of HttpStatus (#[repr(u16)]): {} bytes",
        std::mem::size_of::<HttpStatus>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_status_codes() {
        assert_eq!(HttpStatus::Ok.code(), 200);
        assert_eq!(HttpStatus::NotFound.code(), 404);
        assert!(HttpStatus::Created.is_success());
        assert!(!HttpStatus::BadRequest.is_success());
    }

    #[test]
    fn test_repr_size() {
        assert_eq!(std::mem::size_of::<HttpStatus>(), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Make illegal states unrepresentable": যদি কোনো connection একই সাথে `Connected` এবং
//    `Disconnected` হতে না পারে, তবে দুটি `bool` (`is_connected`, `is_error`) না রেখে একটি `enum`
//    ব্যবহার করুন। এতে ভুল combination তৈরি হওয়াই অসম্ভব হয়ে যায়।
// 2. `#[repr(u16)]` না দিলে compiler নিজের মতো সবচেয়ে ছোট integer সাইজ (যেমন 1 byte `u8`) বেছে নেয়
//    (6টি variant-এর জন্য 1 byte যথেষ্ট)।
