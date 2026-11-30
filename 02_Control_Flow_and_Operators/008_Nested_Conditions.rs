//! # Topic: Nested Conditions (নেস্টেড কন্ডিশন ও পরিচ্ছন্ন রিফ্যাক্টরিং)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - গভীর nested `if` ("Arrow Anti-pattern") কোডের cyclomatic complexity বাড়ায় এবং
//!   review ও maintain করা কঠিন করে।
//! - FAANG code review-তে interviewer দেখতে চান আপনি কীভাবে nested condition-কে
//!   early return, boolean combination, অথবা `match` (tuple matching)-এ refactor করেন।
//!
//! ## Core Concepts:
//! - Nested `if` vs Guard Clauses vs Tuple `match`
//! - Cyclomatic Complexity কমানো

#[derive(Debug, PartialEq)]
pub enum LoanDecision {
    Approved,
    ManualReview,
    Rejected(&'static str),
}

/// Nested `if`-এর তুলনামূলক জটিল রূপ (বোঝার জন্য রাখা হয়েছে)
pub fn evaluate_loan_nested(age: u8, credit_score: u16, has_income: bool) -> LoanDecision {
    if age >= 18 {
        if has_income {
            if credit_score >= 700 {
                LoanDecision::Approved
            } else if credit_score >= 600 {
                LoanDecision::ManualReview
            } else {
                LoanDecision::Rejected("Credit score খুব কম")
            }
        } else {
            LoanDecision::Rejected("নিয়মিত আয়ের প্রমাণ নেই")
        }
    } else {
        LoanDecision::Rejected("বয়স কমপক্ষে ১৮ হতে হবে")
    }
}

/// Idiomatic Refactored রূপ: Guard Clauses ব্যবহার করে ফ্ল্যাট (flat) করা হয়েছে
pub fn evaluate_loan_flat(age: u8, credit_score: u16, has_income: bool) -> LoanDecision {
    if age < 18 {
        return LoanDecision::Rejected("বয়স কমপক্ষে ১৮ হতে হবে");
    }
    if !has_income {
        return LoanDecision::Rejected("নিয়মিত আয়ের প্রমাণ নেই");
    }

    // এখন কেবল credit_score বাকি আছে, যা একটি পরিচ্ছন্ন match বা if-else
    match credit_score {
        700..=850 => LoanDecision::Approved,
        600..=699 => LoanDecision::ManualReview,
        _ => LoanDecision::Rejected("Credit score খুব কম"),
    }
}

fn main() {
    let cases = [
        (17, 750, true),
        (25, 720, false),
        (30, 650, true),
        (28, 760, true),
    ];

    for (age, score, income) in cases {
        let d1 = evaluate_loan_nested(age, score, income);
        let d2 = evaluate_loan_flat(age, score, income);
        println!("Input ({}, {}, {}) => {:?}", age, score, income, d2);
        assert_eq!(d1, d2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nested_and_flat_equivalence() {
        for age in [16, 18, 30] {
            for score in [500, 650, 750] {
                for income in [false, true] {
                    assert_eq!(
                        evaluate_loan_nested(age, score, income),
                        evaluate_loan_flat(age, score, income)
                    );
                }
            }
        }
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Arrow Anti-Pattern এড়ান: ৩ লেভেলের বেশি `if` nesting দেখলে সাথে সাথে guard clause
//    (`if !valid { return ...; }`) বা helper function দিয়ে flatten করুন।
// 2. Tuple Matching: একাধিক boolean flag একসাথে চেক করতে nested `if`-এর বদলে
//    `match (is_admin, is_verified, is_active)` ব্যবহার করলে সব combination দৃশ্যমান হয়।
// 3. Exhaustive Verification: Refactor করার সময় unit test দিয়ে পুরনো ও নতুন ফাংশনের
//    equivalence যাচাই করা production-grade অভ্যাস।
