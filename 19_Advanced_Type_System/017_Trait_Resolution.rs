//! # 017: Trait Resolution (ট্রেইট রেজোলিউশন ও Coherence)
//!
//! ## Core Concepts:
//! - Compiler যখন `x.method()` দেখে, সে নির্দিষ্ট ধাপে method খোঁজে:
//!   1. Inherent methods (`impl Type`) সবসময় Trait methods-এর আগে অগ্রাধিকার পায়।
//!   2. Auto-ref (`&self`, `&mut self`) ও Auto-deref ধাপে ধাপে চেক হয়।
//!   3. Orphan Rule / Coherence নিশ্চিত করে পুরো dependency graph-এ কোনো `impl` conflict করবে না।

pub trait Greeter {
    fn greet(&self) -> &'static str;
}

pub struct Bot;

impl Bot {
    /// Inherent method সবসময় trait method-এর চেয়ে বেশি priority পায়!
    pub fn greet(&self) -> &'static str {
        "Inherent Bot Greeting"
    }
}

impl Greeter for Bot {
    fn greet(&self) -> &'static str {
        "Trait Greeter Greeting"
    }
}

fn main() {
    let bot = Bot;
    println!("Direct call: {}", bot.greet());
    println!("Explicit Trait call: {}", Greeter::greet(&bot));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_method_resolution_precedence() {
        let b = Bot;
        assert_eq!(b.greet(), "Inherent Bot Greeting");
        assert_eq!(<Bot as Greeter>::greet(&b), "Trait Greeter Greeting");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কোনো library upgrade-এ যদি type-এ নতুন inherent method যোগ হয়, তবে একই নামের trait method
//    কল করা আগের কোডের behaviour চুপচাপ বদলে যেতে পারে (তাই Rust API Guidelines সতর্ক থাকতে বলে)!
