//! # 005: RAII Concepts (Resource Acquisition Is Initialization)
//!
//! RAII মূলত C++ থেকে আসা একটি শক্তিশালী সিস্টেম প্রোগ্রামিং প্যাটার্ন যা Rust-এ প্রথম শ্রেণির নাগরিক:
//! - রিসোর্সের **জীবনকাল (Lifetime)** একটি অবজেক্টের **স্কোপের (Scope)** সাথে আবদ্ধ থাকে।
//! - Constructor-এ (`new()` / `open()` / `lock()`) রিসোর্স acquire হয় (অবজেক্ট কখনো invalid অবস্থায় থাকে না)।
//! - Destructor-এ (`Drop`) রিসোর্স release হয় (অর্থাৎ অবজেক্টের lifetime শেষ হলেই cleanup গ্যারান্টিড)।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Transaction Rollback Guards (কমিট না করলে অটো-রোলব্যাক!), Latency Timer Guards, Temporary Directory cleanup।
//! - Exception / Panic Safety: Stack unwinding-এর সময় সব local RAII অবজেক্ট বিপরীত ক্রমে (LIFO) drop হয়।

use std::time::Instant;

/// ১. RAII Scope Timer: স্কোপ শুরুতে তৈরি হয় এবং স্কোপ থেকে বের হলেই সময় লগ করে।
struct ScopedTimer<'a> {
    label: &'a str,
    start: Instant,
}

impl<'a> ScopedTimer<'a> {
    fn start(label: &'a str) -> Self {
        Self {
            label,
            start: Instant::now(),
        }
    }
}

impl<'a> Drop for ScopedTimer<'a> {
    fn drop(&mut self) {
        let elapsed = self.start.elapsed();
        println!("[METRIC] '{}' সম্পন্ন হয়েছে {:?}-এ", self.label, elapsed);
    }
}

/// ২. RAII Database Transaction: `commit()` কল না করলে Drop-এ স্বয়ংক্রিয়ভাবে Rollback হবে!
struct DbTransaction<'a> {
    tx_id: u64,
    committed: bool,
    log: &'a mut Vec<String>,
}

impl<'a> DbTransaction<'a> {
    fn begin(tx_id: u64, log: &'a mut Vec<String>) -> Self {
        log.push(format!("BEGIN tx={}", tx_id));
        Self {
            tx_id,
            committed: false,
            log,
        }
    }

    fn execute(&mut self, sql: &str) {
        self.log.push(format!("EXEC tx={}: {}", self.tx_id, sql));
    }

    fn commit(mut self) {
        self.committed = true;
        self.log.push(format!("COMMIT tx={}", self.tx_id));
        // `self` এখানে move হওয়ায় শেষে Drop চলবে, কিন্তু `committed == true` দেখে আর rollback করবে না
    }
}

impl<'a> Drop for DbTransaction<'a> {
    fn drop(&mut self) {
        if !self.committed {
            self.log.push(format!("ROLLBACK tx={}", self.tx_id));
        }
    }
}

fn main() {
    let _total_timer = ScopedTimer::start("main_workflow");

    let mut audit_log = Vec::new();

    // সফল ট্রানজেকশন (commit কল করা হয়েছে)
    {
        let mut tx1 = DbTransaction::begin(1, &mut audit_log);
        tx1.execute("UPDATE accounts SET balance = balance - 100");
        tx1.commit();
    }

    // ব্যর্থ/অসমাপ্ত ট্রানজেকশন (commit কল না করেই স্কোপ শেষ -> অটো Rollback!)
    {
        let mut tx2 = DbTransaction::begin(2, &mut audit_log);
        tx2.execute("INSERT INTO orders VALUES (42)");
        // ধরুন এখানে কোনো validation fail হয়ে ফাংশন return করে গেল!
    }

    println!("Transaction Audit Log:");
    for entry in &audit_log {
        println!("  {}", entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_auto_rollbacks_without_commit() {
        let mut log = Vec::new();
        {
            let mut tx = DbTransaction::begin(99, &mut log);
            tx.execute("DELETE FROM users");
            // commit() কল করা হয়নি
        }
        assert_eq!(
            log,
            vec![
                "BEGIN tx=99",
                "EXEC tx=99: DELETE FROM users",
                "ROLLBACK tx=99"
            ]
        );
    }

    #[test]
    fn test_transaction_commit_skips_rollback() {
        let mut log = Vec::new();
        {
            let mut tx = DbTransaction::begin(100, &mut log);
            tx.execute("INSERT INTO users");
            tx.commit();
        }
        assert!(!log.iter().any(|l| l.contains("ROLLBACK")));
        assert!(log.last().unwrap().contains("COMMIT tx=100"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ "Destructor Order" জানা জরুরি:
//    - Local variables: ঘোষণার **বিপরীত ক্রমে (LIFO)** drop হয়।
//    - Struct-এর fields: ঘোষণার **সোজাসুজি ক্রমে (Top-to-bottom)** drop হয়।
// ২. `let _ = ScopedTimer::start("x");` লিখলে সেটি **সাথে সাথেই** ওই লাইনেই drop হয়ে যায়!
//    সর্বদা একটি নাম দিন, যেমন `let _timer = ...;`—নাহলে টাইমার ০ ন্যানোসেকেন্ড মাপবে! এটি অত্যন্ত কমন বাগ!
// ৩. RAII-র সাথে `#[must_use]` অ্যাট্রিবিউট দিলে কেউ গার্ড ভুলে ফেলে রাখলে কম্পাইলার ওয়ার্নিং দেয়।
