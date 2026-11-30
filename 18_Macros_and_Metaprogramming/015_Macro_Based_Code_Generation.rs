//! # 015: Macro-Based Code Generation (Boilerplate নির্মূল ও Lookup Tables)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - HTTP Status Codes, Error Code Mapping, বা Protocol Opcodes-এর মতো রিপিটেটিভ match/enum
//!   কোড এক জায়গা থেকে generate করলে copy-paste বাগ পুরোপুরি দূর হয়।

macro_rules! define_http_statuses {
    ( $( $variant:ident = ($code:expr, $reason:expr) ),* $(,)? ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum HttpStatus {
            $( $variant, )*
        }

        impl HttpStatus {
            pub const fn code(self) -> u16 {
                match self {
                    $( HttpStatus::$variant => $code, )*
                }
            }
            pub const fn reason(self) -> &'static str {
                match self {
                    $( HttpStatus::$variant => $reason, )*
                }
            }
            pub fn from_code(code: u16) -> Option<Self> {
                match code {
                    $( $code => Some(HttpStatus::$variant), )*
                    _ => None,
                }
            }
        }
    };
}

define_http_statuses! {
    Ok = (200, "OK"),
    Created = (201, "Created"),
    BadRequest = (400, "Bad Request"),
    Unauthorized = (401, "Unauthorized"),
    NotFound = (404, "Not Found"),
    TooManyRequests = (429, "Too Many Requests"),
    InternalServerError = (500, "Internal Server Error"),
}

fn main() {
    let s = HttpStatus::TooManyRequests;
    println!("Status: {} {}", s.code(), s.reason());
    println!("Parsed 404: {:?}", HttpStatus::from_code(404));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generated_enum_methods() {
        assert_eq!(HttpStatus::Ok.code(), 200);
        assert_eq!(HttpStatus::from_code(429), Some(HttpStatus::TooManyRequests));
        assert_eq!(HttpStatus::from_code(999), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `build.rs` বনাম Macros: বাইরের schema ফাইল (যেমন `.proto` ফাইল বা OpenAPI YAML) থেকে
//    কোড জেনারেট করতে `build.rs` + `OUT_DIR` ব্যবহার করা হয়; আর Rust কোডের ভেতর থেকে করতে Macro!
