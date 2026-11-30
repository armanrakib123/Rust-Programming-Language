//! # 019: Typestate Pattern (টাইপস্টেট প্যাটার্ন — Compile-Time State Machine!)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - "Make illegal states unrepresentable!"
//! - ধরুন একটি HTTP Request বা DB Transaction-এ `connect()` না করে `query()` কল করলে runtime-এ
//!   crash হতো। **Typestate Pattern** দিয়ে আপনি সেই ভুল কলটিকে **Compile Error** বানিয়ে দিতে পারেন!

use std::marker::PhantomData;

pub struct Draft;
pub struct Signed;
pub struct Submitted;

pub struct Transaction<State> {
    payload: String,
    _state: PhantomData<State>,
}

impl Transaction<Draft> {
    pub fn new(payload: impl Into<String>) -> Self {
        Self {
            payload: payload.into(),
            _state: PhantomData,
        }
    }

    /// Ownership `self` নেওয়ায় পুরনো `Draft` আর ব্যবহার করা যাবে না — শুধু `Signed` পাওয়া যাবে!
    pub fn sign(self, key: &str) -> Transaction<Signed> {
        Transaction {
            payload: format!("{}|sig:{}", self.payload, key),
            _state: PhantomData,
        }
    }
}

impl Transaction<Signed> {
    pub fn submit(self) -> Transaction<Submitted> {
        println!("Submitting signed tx: {}", self.payload);
        Transaction {
            payload: self.payload,
            _state: PhantomData,
        }
    }
}

impl Transaction<Submitted> {
    pub fn receipt(&self) -> &str {
        &self.payload
    }
}

fn main() {
    let tx = Transaction::new("pay:$500");
    // tx.submit(); // <-- Compile Error! Draft অবস্থায় submit করাই যাবে না!
    let signed = tx.sign("ed25519_key");
    let done = signed.submit();
    println!("Receipt: {}", done.receipt());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typestate_transitions() {
        let receipt = Transaction::new("tx1")
            .sign("secret")
            .submit()
            .receipt()
            .to_string();
        assert_eq!(receipt, "tx1|sig:secret");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Typestate pattern Rust-এর `move semantics`-এর ওপর দাঁড়িয়ে আছে: state transition মেথড
//    `self` consume করায় পুরনো state পুনরায় ব্যবহার (Replay / Double-Submit bug) অসম্ভব!
