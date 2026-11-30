//! # 017: Complex Data Modeling ("Make Illegal States Unrepresentable")
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! এটি Domain-Driven Design (DDD) ও Rust Data Modeling-এর সবচেয়ে শক্তিশালী নীতি।
//! ধরুন একটি Order সিস্টেমে আপনি সব field একটি struct-এ `Option<...>` ও `bool` হিসেবে রাখলেন:
//! `is_shipped: bool`, `tracking_id: Option<String>`, `cancelled_reason: Option<String>`।
//! এতে `is_shipped = true` কিন্তু `tracking_id = None` ও `cancelled_reason = Some(...)`-এর মতো
//! **অবৈধ (impossible) অবস্থা** তৈরি হয়ে যায় এবং runtime-এ অসংখ্য `if` চেক লিখতে হয়!
//!
//! ## Core Concepts:
//! - **Product Types (`struct`)**: "A **এবং** B উভয়ই আছে" (AND relationship)।
//! - **Sum Types (`enum`)**: "হয় A, **অথবা** B, **অথবা** C" (OR / XOR relationship)।
//! - Product + Sum types সঠিকভাবে মিশিয়ে এমন ডেটা মডেল তৈরি করা যায় যেখানে অবৈধ অবস্থা compile-ই হয় না!

#[derive(Debug, Clone, PartialEq)]
struct LineItem {
    sku: String,
    qty: u32,
    unit_price_cents: u64,
}

#[derive(Debug, Clone, PartialEq)]
struct TrackingInfo {
    carrier: String,
    tracking_number: String,
}

/// প্রতিটি Order State-এ ঠিক যে ডেটা থাকা যৌক্তিক, কেবল সেটাই রাখা হয়েছে!
#[derive(Debug, Clone, PartialEq)]
enum OrderLifecycle {
    /// Draft অবস্থায় item যোগ/বিয়োগ করা যায়; tracking বা cancel reason থাকতে পারে না।
    Draft { items: Vec<LineItem> },
    /// Paid অবস্থায় total amount নির্দিষ্ট ও locked।
    Paid {
        items: Vec<LineItem>,
        total_cents: u64,
        receipt_id: String,
    },
    /// Shipped অবস্থায় অবশ্যই TrackingInfo থাকতে হবে (`Option` নয়, guaranteed!)।
    Shipped {
        receipt_id: String,
        tracking: TrackingInfo,
    },
    /// Cancelled অবস্থায় অবশ্যই কারণ থাকতে হবে।
    Cancelled { reason: String },
}

struct Order {
    id: u64,
    state: OrderLifecycle,
}

impl Order {
    fn new(id: u64) -> Self {
        Self {
            id,
            state: OrderLifecycle::Draft { items: Vec::new() },
        }
    }

    fn add_item(&mut self, item: LineItem) -> Result<(), &'static str> {
        match &mut self.state {
            OrderLifecycle::Draft { items } => {
                items.push(item);
                Ok(())
            }
            _ => Err("Cannot add items unless order is in Draft state"),
        }
    }

    fn pay(&mut self, receipt_id: String) -> Result<(), &'static str> {
        let OrderLifecycle::Draft { items } = &mut self.state else {
            return Err("Only Draft orders can be paid");
        };
        if items.is_empty() {
            return Err("Cannot pay for an empty order");
        }
        let total_cents = items.iter().map(|i| i.unit_price_cents * u64::from(i.qty)).sum();
        let moved_items = std::mem::take(items);
        self.state = OrderLifecycle::Paid {
            items: moved_items,
            total_cents,
            receipt_id,
        };
        Ok(())
    }

    fn ship(&mut self, tracking: TrackingInfo) -> Result<(), &'static str> {
        let OrderLifecycle::Paid { receipt_id, .. } = &mut self.state else {
            return Err("Only Paid orders can be shipped");
        };
        let moved_receipt = std::mem::take(receipt_id);
        self.state = OrderLifecycle::Shipped {
            receipt_id: moved_receipt,
            tracking,
        };
        Ok(())
    }
}

fn main() {
    println!("=== 017: Complex Data Modeling ===");
    let mut order = Order::new(5001);
    order
        .add_item(LineItem {
            sku: "BOOK-RUST".into(),
            qty: 2,
            unit_price_cents: 4500,
        })
        .unwrap();
    order.pay("RCPT-2026".into()).unwrap();
    order
        .ship(TrackingInfo {
            carrier: "DHL".into(),
            tracking_number: "DHL-998877".into(),
        })
        .unwrap();

    println!("Order #{} final state: {:?}", order.id, order.state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_lifecycle_enforces_rules() {
        let mut o = Order::new(1);
        assert!(o.pay("R1".into()).is_err()); // খালি অর্ডার pay করা যাবে না
        o.add_item(LineItem {
            sku: "X".into(),
            qty: 1,
            unit_price_cents: 100,
        })
        .unwrap();
        assert!(o.ship(TrackingInfo {
            carrier: "FedEx".into(),
            tracking_number: "123".into()
        }).is_err()); // Pay না করে ship করা যাবে না
        o.pay("R1".into()).unwrap();
        assert!(o.add_item(LineItem {
            sku: "Y".into(),
            qty: 1,
            unit_price_cents: 50,
        }).is_err()); // Pay করার পর item যোগ করা যাবে না
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. System Design Interview-এ "How would you model an Order / Workflow engine?" প্রশ্নে
//    boolean flags + nullable fields-এর বদলে Sum Type (`enum`) দিয়ে স্টেট আলাদা করলে
//    interviewer অত্যন্ত মুগ্ধ হন—কারণ এতে data inconsistency-র পুরো শ্রেণিটাই বিলুপ্ত হয়।
// 2. Non-empty collection invariant দরকার হলে `struct NonEmptyVec<T> { head: T, tail: Vec<T> }`
//    প্যাটার্ন ব্যবহার করা হয়—যা compile-time-এ নিশ্চিত করে অন্তত ১টি item আছেই!
