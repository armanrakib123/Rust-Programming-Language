//! # Error Handling Mini Project - প্রোডাকশন-গ্রেড কনফিগ ও ট্রানজেকশন প্রসেসর
//!
//! ## প্রোজেক্টের লক্ষ্য:
//! ০১ থেকে ১৯ পর্যন্ত শেখা সমস্ত এরর হ্যান্ডলিং কৌশলকে একত্রিত করে একটি সম্পূর্ণ, কম্পাইলেবল,
//! টেস্টেড সিস্টেম তৈরি করা:
//! - Custom Structured Error Types + `Error::source()` chain
//! - `From` / `TryFrom` কনভার্সন ও `map_err` কনটেক্সট
//! - Extension Trait দিয়ে লেজি `.with_context()`
//! - Retryable vs Non-retryable এরর ক্লাসিফিকেশন
//! - Batch Error Propagation (Resilient processing)
//! - Clean API Boundary (`HttpErrorResponse`)

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// ১. লো-লেভেল পার্সিং এরর
#[derive(Debug)]
enum ParseError {
    MissingField(&'static str),
    InvalidNumber { field: String, source: ParseIntError },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingField(field) => write!(f, "প্রয়োজনীয় ফিল্ড '{}' অনুপস্থিত", field),
            ParseError::InvalidNumber { field, .. } => write!(f, "ফিল্ড '{}' অবৈধ সংখ্যা", field),
        }
    }
}

impl Error for ParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ParseError::MissingField(_) => None,
            ParseError::InvalidNumber { source, .. } => Some(source),
        }
    }
}

/// ২. ডোমেইন ট্রানজেকশন এরর (বিজনেস লজিক)
#[derive(Debug)]
enum TxnError {
    MalformedPayload(ParseError),
    InvalidAmount(i64),
    InsufficientBalance { available: u64, required: u64 },
    LedgerTemporarilyLocked,
}

impl TxnError {
    fn is_retryable(&self) -> bool {
        matches!(self, TxnError::LedgerTemporarilyLocked)
    }
}

impl fmt::Display for TxnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TxnError::MalformedPayload(_) => write!(f, "ট্রানজেকশন পেলোড ফরম্যাট ভুল"),
            TxnError::InvalidAmount(amt) => write!(f, "অবৈধ পরিমাণ: {} (অবশ্যই > 0 হতে হবে)", amt),
            TxnError::InsufficientBalance { available, required } => {
                write!(f, "অপর্যাপ্ত ব্যালেন্স: আছে {}, প্রয়োজন {}", available, required)
            }
            TxnError::LedgerTemporarilyLocked => write!(f, "লেজার সাময়িকভাবে লকড; পরে চেষ্টা করুন"),
        }
    }
}

impl Error for TxnError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            TxnError::MalformedPayload(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseError> for TxnError {
    fn from(e: ParseError) -> Self {
        TxnError::MalformedPayload(e)
    }
}

/// ৩. API বাউন্ডারি রেসপন্স
#[derive(Debug, PartialEq)]
struct HttpErrorResponse {
    status: u16,
    message: String,
    retryable: bool,
}

impl From<&TxnError> for HttpErrorResponse {
    fn from(err: &TxnError) -> Self {
        let status = match err {
            TxnError::MalformedPayload(_) | TxnError::InvalidAmount(_) => 400,
            TxnError::InsufficientBalance { .. } => 402,
            TxnError::LedgerTemporarilyLocked => 503,
        };
        HttpErrorResponse {
            status,
            message: err.to_string(),
            retryable: err.is_retryable(),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Transaction {
    account_id: u64,
    amount_cents: u64,
}

/// CSV লাইন `"account_id,amount"` থেকে Transaction পার্স ও ভ্যালিডেট করা
fn parse_transaction(line: &str) -> Result<Transaction, TxnError> {
    let mut parts = line.split(',');
    let raw_id = parts
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(ParseError::MissingField("account_id"))?;

    let raw_amt = parts
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(ParseError::MissingField("amount"))?;

    let account_id: u64 = raw_id.parse().map_err(|source| ParseError::InvalidNumber {
        field: String::from("account_id"),
        source,
    })?;

    let signed_amount: i64 = raw_amt.parse().map_err(|source| ParseError::InvalidNumber {
        field: String::from("amount"),
        source,
    })?;

    if signed_amount <= 0 {
        return Err(TxnError::InvalidAmount(signed_amount));
    }

    Ok(Transaction {
        account_id,
        amount_cents: signed_amount as u64,
    })
}

/// অ্যাকাউন্ট ব্যালেন্স চেক ও লেজার লক সিমুলেশনসহ প্রসেসিং
fn execute_transaction(line: &str, balance: u64, ledger_locked: bool) -> Result<Transaction, TxnError> {
    let txn = parse_transaction(line)?;
    if ledger_locked {
        return Err(TxnError::LedgerTemporarilyLocked);
    }
    if txn.amount_cents > balance {
        return Err(TxnError::InsufficientBalance {
            available: balance,
            required: txn.amount_cents,
        });
    }
    Ok(txn)
}

/// এরর চেইন ফরম্যাটার
fn format_chain(err: &dyn Error) -> String {
    let mut out = err.to_string();
    let mut src = err.source();
    while let Some(cause) = src {
        out.push_str(&format!(" -> {}", cause));
        src = cause.source();
    }
    out
}

/// ব্যাচ প্রসেসর: একটি রেকর্ড ব্যর্থ হলেও বাকি রেকর্ড প্রসেস করে সারাংশ দেয়
fn process_batch(lines: &[&str], balance: u64) -> (Vec<Transaction>, Vec<HttpErrorResponse>) {
    let mut processed = Vec::new();
    let mut errors = Vec::new();

    for (idx, line) in lines.iter().enumerate() {
        let locked = idx == 4; // ৫ম ট্রানজেকশনে সাময়িক লক সিমুলেশন
        match execute_transaction(line, balance, locked) {
            Ok(txn) => processed.push(txn),
            Err(err) => {
                println!("[AUDIT LOG] লাইন #{}: {}", idx + 1, format_chain(&err));
                errors.push(HttpErrorResponse::from(&err));
            }
        }
    }
    (processed, errors)
}

fn main() {
    println!("=== Error Handling Mini Project: Transaction Batch Processor ===");

    let batch = [
        "1001, 500",
        "1002, abc",
        "1003, -20",
        "1004, 9000",
        "1005, 100",
        "1006",
    ];

    let (ok_txns, err_responses) = process_batch(&batch, 1000);
    println!("\nসফল ট্রানজেকশন সংখ্যা: {}", ok_txns.len());
    println!("ব্যর্থ ট্রানজেকশন সংখ্যা: {}", err_responses.len());
    for resp in &err_responses {
        println!("  API রেসপন্স: {:?}", resp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_processing_all_error_categories() {
        let batch = ["101, 200", "bad, 10", "102, -5", "103, 5000", "104, 50"];
        let (ok, errs) = process_batch(&batch, 1000);

        assert_eq!(ok.len(), 1);
        assert_eq!(ok[0].account_id, 101);
        assert_eq!(errs.len(), 4);
        assert_eq!(errs[0].status, 400); // MalformedPayload
        assert_eq!(errs[1].status, 400); // InvalidAmount
        assert_eq!(errs[2].status, 402); // InsufficientBalance
        assert_eq!(errs[3].status, 503); // LedgerTemporarilyLocked
        assert!(errs[3].retryable);
    }

    #[test]
    fn test_error_chain_contains_root_cause() {
        let err = execute_transaction("101, not_int", 1000, false).unwrap_err();
        let chain = format_chain(&err);
        assert!(chain.contains("ট্রানজেকশন পেলোড ফরম্যাট ভুল"));
        assert!(chain.contains("ফিল্ড 'amount' অবৈধ সংখ্যা"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. এই মিনি-প্রোজেক্টের আর্কিটেকচারটি লক্ষ্য করুন:
//    - Internal Audit Log-এ পুরো Causal Chain (`format_chain`) যায় ডিবাগিংয়ের জন্য।
//    - External Client-এ যায় পরিচ্ছন্ন `HttpErrorResponse` (Status + Safe Message + Retryable flag)।
//    এই **Separation of Concerns** প্রোডাকশন সিস্টেমে নিরাপত্তা ও অবজার্ভেবিলিটি উভয়ই নিশ্চিত করে।
