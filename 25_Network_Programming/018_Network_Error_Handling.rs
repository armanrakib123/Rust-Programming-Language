//! # 018_Network_Error_Handling: Network Error Handling (নেটওয়ার্ক এরর ক্যাটাগরাইজেশন)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Transient Error (retryable) বনাম Permanent Error (non-retryable)।
//!
#[derive(Debug, PartialEq)]
pub enum NetworkErrorKind {
    TransientTimeout,
    ConnectionRefused,
    BadRequest,
}

pub fn is_retryable(kind: &NetworkErrorKind) -> bool {
    matches!(kind, NetworkErrorKind::TransientTimeout)
}

fn main() {
    assert!(is_retryable(&NetworkErrorKind::TransientTimeout));
    assert!(!is_retryable(&NetworkErrorKind::BadRequest));
    println!("Network error categorization verified.");
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. 503 Service Unavailable, 429 Too Many Requests -> Retryable; 400 Bad Request -> Non-retryable।
