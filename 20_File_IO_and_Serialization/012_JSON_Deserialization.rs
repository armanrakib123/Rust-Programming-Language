//! # 012: JSON Deserialization (Serde দিয়ে JSON ডিসিরিয়ালাইজেশন)
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! serde = { version = "1.0", features = ["derive"] }
//! serde_json = "1.0"
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - API রিকোয়েস্ট পার্সিং, ক্লাউড ইভেন্ট প্রসেসিং এবং ডিসিরিয়ালাইজেশনের সময় টাইপ সেফটি ও ভ্যালিডেশন অত্যন্ত জরুরি।
//! - Untrusted ইনপুট থেকে ডিনায়াল অফ সার্ভিস (DoS) আক্রমণ ঠেকাতে সঠিক এরর হ্যান্ডলিং ও লিমিট দরকার।

// Standalone demonstration of JSON Parsing principles
#[derive(Debug, PartialEq)]
pub struct ServerResponse {
    pub code: u16,
    pub message: String,
}

impl ServerResponse {
    pub fn parse_simple_json(json_str: &str) -> Result<Self, &'static str> {
        // সহজ পার্সার লজিক (Serde-এর অভ্যন্তরীণ বিহেভিয়ার প্রদর্শন)
        let trimmed = json_str.trim();
        if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
            return Err("Invalid JSON: missing braces");
        }
        
        let mut code = None;
        let mut message = None;

        let content = &trimmed[1..trimmed.len() - 1];
        for pair in content.split(',') {
            let mut kv = pair.split(':');
            let key = kv.next().ok_or("Missing key")?.trim().trim_matches('"');
            let val = kv.next().ok_or("Missing val")?.trim();

            match key {
                "code" => code = Some(val.parse::<u16>().map_err(|_| "Invalid code number")?),
                "message" => message = Some(val.trim_matches('"').to_string()),
                _ => {}
            }
        }

        Ok(Self {
            code: code.ok_or("Field 'code' missing")?,
            message: message.ok_or("Field 'message' missing")?,
        })
    }
}

fn main() {
    let payload = r#"{"code": 200, "message": "OK"}"#;
    match ServerResponse::parse_simple_json(payload) {
        Ok(resp) => println!("Parsed: code={}, message='{}'", resp.code, resp.message),
        Err(e) => eprintln!("Parse error: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_deserialization() {
        let input = r#"{"code": 404, "message": "Not Found"}"#;
        let parsed = ServerResponse::parse_simple_json(input).unwrap();
        assert_eq!(parsed, ServerResponse { code: 404, message: "Not Found".to_string() });
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `serde_json::Value` বনাম Strongly Typed Structs:
//    - `serde_json::Value` ডাইনামিক হলেও এটি অতিরিক্ত হিপ এলোকেশন করে এবং ধীরগতি।
//    - প্রোডাকশনে সর্বদা কাস্টম `#[derive(Deserialize)]` স্ট্রাক্ট ব্যবহার করা উচিত।
