//! # 007: Nested Modules (Domain-Driven Module Hierarchy)
//!
//! এই ফাইলে বাস্তব Production System-এর মতো গভীরভাবে সাজানো Nested Modules এবং
//! মাঝখানের module `pub` না হলে কী হয় (Privacy Barrier) তা দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Domain-Driven Design (DDD)-এ `domain`, `application`, `infrastructure` স্তরে কোড সাজাতে Nested Modules ব্যবহৃত হয়।
//! - **Critical Rule**: ভেতরের কোনো function `pub` হলেও যদি তার কোনো ancestor `mod` private হয়, তবে বাইরে থেকে তা access করা যাবে না!

pub mod ecommerce {
    // `pub` করা হয়েছে, তাই বাইরে থেকে দৃশ্যমান
    pub mod catalog {
        #[derive(Debug, Clone)]
        pub struct Product {
            pub id: u64,
            pub title: String,
            price_cents: u64,
        }

        impl Product {
            pub fn new(id: u64, title: &str, price_cents: u64) -> Self {
                Self {
                    id,
                    title: title.to_string(),
                    price_cents,
                }
            }

            pub fn price_cents(&self) -> u64 {
                self.price_cents
            }
        }
    }

    // `pub mod` -> public sub-module
    pub mod checkout {
        use super::catalog::Product;

        // Private sub-module: বাইরে থেকে দেখা যাবে না, কিন্তু `checkout` এটি ব্যবহার করতে পারবে!
        mod tax_engine {
            pub fn calculate_vat(amount: u64) -> u64 {
                amount * 15 / 100
            }
        }

        pub fn compute_total(product: &Product, qty: u64) -> u64 {
            let subtotal = product.price_cents() * qty;
            // `tax_engine` private হলেও `compute_total` তার sibling/parent-এ থাকায় call করতে পারে
            let vat = tax_engine::calculate_vat(subtotal);
            subtotal + vat
        }
    }
}

fn main() {
    use ecommerce::catalog::Product;
    use ecommerce::checkout;

    let laptop = Product::new(1, "ThinkPad Rust Edition", 100_000);
    let total = checkout::compute_total(&laptop, 2);
    println!("Product: {} | Total (with 15% VAT): {} cents", laptop.title, total);

    // ecommerce::checkout::tax_engine::calculate_vat(100); // <-- Compile Error: `tax_engine` is private!
}

#[cfg(test)]
mod tests {
    use super::ecommerce::{catalog::Product, checkout};

    #[test]
    fn test_compute_total_includes_vat() {
        let item = Product::new(10, "Keyboard", 1000);
        // subtotal = 2000, VAT (15%) = 300 -> total = 2300
        assert_eq!(checkout::compute_total(&item, 2), 2300);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Privacy Barrier প্যাটার্ন: একটি `mod internal { pub fn secret() {} }` লিখলে `secret()` হলো `pub`,
//    কিন্তু `internal` private হওয়ায় তা external callers-এর কাছে সম্পূর্ণ লুকানো থাকে—অথচ `internal`-এর
//    parent module সেটি ব্যবহার করতে পারে।
// 2. খুব গভীর nesting (> 4 levels) এড়িয়ে চলুন; `pub use` (re-export) দিয়ে flat public API তৈরি করুন।
