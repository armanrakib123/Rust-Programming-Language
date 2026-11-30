//! # 015: Dynamic Dispatch (ডাইনামিক ডিসপ্যাচ)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Runtime polymorphism, middleware chains, dependency injection এবং extensible plugin system-এ
//!   Dynamic Dispatch ব্যবহৃত হয়।
//! - Latency-critical system-এ vtable lookup-এর cost বোঝা খুবই জরুরি।
//!
//! ## Core Concepts:
//! - Dynamic dispatch (`&dyn Trait` / `Box<dyn Trait>`) runtime-এ **vtable** (virtual method table)
//!   থেকে ফাংশনের address খুঁজে বের করে কল করে।
//! - এর ফলে binary size ছোট থাকে (code bloat হয় না), কিন্তু compiler মেথডকে **inline** করতে পারে না।

pub trait PaymentGateway {
    fn provider_name(&self) -> &'static str;
    fn charge(&self, amount_cents: u64) -> Result<String, String>;
}

pub struct StripeGateway;
impl PaymentGateway for StripeGateway {
    fn provider_name(&self) -> &'static str {
        "Stripe"
    }
    fn charge(&self, amount_cents: u64) -> Result<String, String> {
        Ok(format!("Stripe charged {} cents", amount_cents))
    }
}

pub struct PaypalGateway;
impl PaymentGateway for PaypalGateway {
    fn provider_name(&self) -> &'static str {
        "PayPal"
    }
    fn charge(&self, amount_cents: u64) -> Result<String, String> {
        if amount_cents == 0 {
            return Err("Amount must be > 0".into());
        }
        Ok(format!("PayPal charged {} cents", amount_cents))
    }
}

/// Runtime config-এর ওপর ভিত্তি করে কোন gateway ব্যবহার হবে তা ঠিক হয় — এখানে Dynamic Dispatch আদর্শ।
pub fn select_gateway(use_stripe: bool) -> Box<dyn PaymentGateway> {
    if use_stripe {
        Box::new(StripeGateway)
    } else {
        Box::new(PaypalGateway)
    }
}

/// `&dyn PaymentGateway` নেওয়ায় caller-এর কাছে প্রতিটি concrete type-এর জন্য আলাদা monomorphized
/// ফাংশন তৈরি হয় না।
pub fn process_checkout(gateway: &dyn PaymentGateway, cents: u64) -> String {
    match gateway.charge(cents) {
        Ok(receipt) => format!("[{}] OK: {}", gateway.provider_name(), receipt),
        Err(e) => format!("[{}] ERR: {}", gateway.provider_name(), e),
    }
}

fn main() {
    let gw = select_gateway(false);
    println!("{}", process_checkout(gw.as_ref(), 2500));
    println!("{}", process_checkout(&StripeGateway, 1000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dynamic_dispatch_selection() {
        let stripe = select_gateway(true);
        assert_eq!(stripe.provider_name(), "Stripe");

        let paypal = select_gateway(false);
        assert!(process_checkout(paypal.as_ref(), 0).contains("ERR"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Dynamic dispatch performance impact: প্রতিটি কল-এ একটি pointer indirection (vtable lookup)
//    হয় এবং CPU branch predictor/inlining বাধাগ্রস্ত হতে পারে। তাই hot loop-এ static dispatch ভালো।
// 2. Object-safe না হলে trait-কে `dyn Trait` হিসেবে ব্যবহার করা যায় না।
