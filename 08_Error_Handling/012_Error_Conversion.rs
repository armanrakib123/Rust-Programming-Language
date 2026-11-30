//! # Error Conversion - বিভিন্ন লেয়ারের এরর টাইপের মধ্যে নিরাপদ রূপান্তর
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! Clean Architecture বা Hexagonal Architecture-এ প্রতিটি লেয়ারের নিজস্ব এরর টাইপ থাকে:
//! - **Infrastructure Layer**: `io::Error`, `ParseIntError`
//! - **Domain / Business Layer**: `InventoryError`, `PricingError`
//! - **Presentation / API Layer**: `HttpError` (status code + JSON message)
//! নিম্নতর লেয়ারের এররকে উচ্চতর লেয়ারের এররে রূপান্তর করাই হলো **Error Conversion**,
//! যাতে উপরের লেয়ার নিচের ইমপ্লিমেন্টেশন ডিটেইলস (যেমন SQL টেবিলের নাম) লিক না করে।
//!
//! ## Core Concepts:
//! 1. **Explicit Conversion (`map_err`)**: যখন একই টাইপের এরর বিভিন্ন কনটেক্সটে আলাদা মানে বহন করে।
//! 2. **Implicit Conversion (`From` + `?`)**: যখন একটি টাইপ থেকে অন্য টাইপে ম্যাপিং সর্বদা ১-টু-১ এবং অম্বিগুয়িটি-মুক্ত।
//! 3. **Adapter / Wrapper Functions**: লেয়ার বাউন্ডারিতে এরর স্যানিটাইজ করা।

use std::fmt;
use std::num::ParseFloatError;
use std::num::ParseIntError;

/// Domain-level error: কলারকে বুঝতে হবে কোয়ান্টিটি নাকি প্রাইস ভুল ছিল।
/// লক্ষ্য করুন: `ParseIntError` এবং `ParseFloatError` ছাড়াও দুটি `ParseIntError` ভিন্ন ফিল্ড থেকে আসতে পারে!
#[derive(Debug, PartialEq)]
enum OrderValidationError {
    InvalidQuantity(String),
    InvalidUnitPrice(String),
    NegativeValue { field: &'static str },
}

impl fmt::Display for OrderValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderValidationError::InvalidQuantity(msg) => write!(f, "ভুল পরিমাণ (Quantity): {}", msg),
            OrderValidationError::InvalidUnitPrice(msg) => write!(f, "ভুল একক মূল্য (Price): {}", msg),
            OrderValidationError::NegativeValue { field } => {
                write!(f, "ফিল্ড '{}' ঋণাত্মক হতে পারবে না", field)
            }
        }
    }
}

impl std::error::Error for OrderValidationError {}

/// এখানে `From<ParseFloatError>` সরাসরি ব্যবহার করা নিরাপদ, কারণ কেবল মূল্যই float।
impl From<ParseFloatError> for OrderValidationError {
    fn from(err: ParseFloatError) -> Self {
        OrderValidationError::InvalidUnitPrice(err.to_string())
    }
}

/// API Layer Error যা ক্লায়েন্টকে দেখানোর উপযোগী (কোনো ইন্টার্নাল ডিটেইল লিক করে না)
#[derive(Debug, PartialEq)]
struct ApiResponseError {
    status: u16,
    code: &'static str,
    user_message: String,
}

impl From<OrderValidationError> for ApiResponseError {
    fn from(err: OrderValidationError) -> Self {
        match err {
            OrderValidationError::InvalidQuantity(_) | OrderValidationError::InvalidUnitPrice(_) => {
                ApiResponseError {
                    status: 400,
                    code: "ERR_BAD_FORMAT",
                    user_message: err.to_string(),
                }
            }
            OrderValidationError::NegativeValue { .. } => ApiResponseError {
                status: 422,
                code: "ERR_UNPROCESSABLE_ENTITY",
                user_message: err.to_string(),
            },
        }
    }
}

/// ডোমেইন লজিক: যেখানে `map_err` এবং `From` উভয় কনভার্সন দেখানো হয়েছে।
fn compute_order_total(qty_str: &str, price_str: &str) -> Result<f64, OrderValidationError> {
    // একই ParseIntError হলেও map_err দিয়ে স্পষ্ট কনটেক্সট যোগ করা হলো
    let qty: i32 = qty_str
        .trim()
        .parse()
        .map_err(|e: ParseIntError| OrderValidationError::InvalidQuantity(e.to_string()))?;

    if qty < 0 {
        return Err(OrderValidationError::NegativeValue { field: "quantity" });
    }

    // এখানে `?` স্বয়ংক্রিয়ভাবে `From<ParseFloatError>` ব্যবহার করবে
    let price: f64 = price_str.trim().parse()?;
    if price < 0.0 {
        return Err(OrderValidationError::NegativeValue { field: "price" });
    }

    Ok((qty as f64) * price)
}

/// API হ্যান্ডলার: Domain error-কে স্বয়ংক্রিয়ভাবে ApiResponseError-এ রূপান্তর করে।
fn handle_order_request(qty_str: &str, price_str: &str) -> Result<String, ApiResponseError> {
    let total = compute_order_total(qty_str, price_str)?; // From<OrderValidationError> ব্যবহৃত হচ্ছে
    Ok(format!("{{\"total\": {:.2}}}", total))
}

fn main() {
    println!("=== Error Conversion (Layer Boundary) ডেমো ===");

    let requests = [
        ("5", "19.99"),
        ("abc", "19.99"),
        ("3", "free"),
        ("-2", "10.0"),
    ];

    for (q, p) in requests {
        match handle_order_request(q, p) {
            Ok(json) => println!("200 OK => {}", json),
            Err(api_err) => println!(
                "{} [{}] => {}",
                api_err.status, api_err.code, api_err.user_message
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_order_total_ok() {
        let total = compute_order_total("4", "12.5").unwrap();
        assert!((total - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_api_error_conversion() {
        let err1 = handle_order_request("bad", "10.0").unwrap_err();
        assert_eq!(err1.status, 400);
        assert_eq!(err1.code, "ERR_BAD_FORMAT");

        let err2 = handle_order_request("-1", "10.0").unwrap_err();
        assert_eq!(err2.status, 422);
        assert_eq!(err2.code, "ERR_UNPROCESSABLE_ENTITY");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. সব এররের জন্য অন্ধভাবে `From` ইমপ্লিমেন্ট করবেন না! যেমন একটি ফাংশন যদি দুইটি ভিন্ন ফাইল পড়ে
//    (config.toml ও secrets.key), তবে দুটি থেকেই `io::Error` আসবে। `From<io::Error>` ব্যবহার করলে
//    বোঝা যাবে না কোন ফাইলটি ব্যর্থ হয়েছে—সেখানে `.map_err(...)` ব্যবহার করাই সঠিক।
// ২. Boundary conversion (Domain -> HTTP/gRPC) খুবই গুরুত্বপূর্ণ যাতে ডেটাবেস এরর মেসেজ সরাসরি
//    পাবলিক API রেসপন্সে লিক না হয় (Security best practice)।
