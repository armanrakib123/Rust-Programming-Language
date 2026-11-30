//! # Trait Upcasting (ট্রেইট আপকাস্টিং: `&dyn Sub` -> `&dyn Super`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - বড় সিস্টেমে অনেক সময় একটি `Box<dyn SubTrait>` বা `&dyn SubTrait`-কে এমন একটি ফাংশনে
//!   পাঠাতে হয় যা শুধু `&dyn SuperTrait` গ্রহণ করে (যেমন `Any` বা `Display` বা `Resource`)।
//! - Rust 1.86 থেকে compiler native trait upcasting সমর্থন করে, তবে production code-এ
//!   (এবং পুরোনো Rust toolchain compatibility-র জন্য) explicit `as_super` helper pattern-টিও
//!   ব্যাপকভাবে ব্যবহৃত হয়।
//!
//! Core Concepts:
//! - Subtrait-এর vtable-এ Supertrait-এর method pointers ও metadata থাকে (বা explicit conversion
//!   method-এর মাধ্যমে `&dyn Super` তৈরি করা যায়)।
//! - Upcasting করলে কেবল vtable pointer-টি Supertrait-এর vtable-এ পরিবর্তিত হয়; মূল data pointer একই থাকে।
//!
//! Time & Space Complexity:
//! - Runtime cost: `O(1)` (কোনো heap allocation নেই, কেবল pointer adjustment)।

use std::any::Any;

/// সুপারট্রেইট: যেকোনো Identifiable service component
pub trait Component {
    fn name(&self) -> &str;
}

/// সাবট্রেইট: `Component`-এর উপর নির্ভরশীল, এবং `as_component` ও `as_any` helper দেয়
/// যা সব Rust version-এ 100% নির্ভুলভাবে Trait Upcasting করতে সক্ষম।
pub trait HealthCheckable: Component {
    fn is_healthy(&self) -> bool;

    /// Explicit upcast to Supertrait `&dyn Component`
    /// (Rust 1.86+-এ সরাসরি `sub as &dyn Component` লেখা যায়, কিন্তু এই pattern-টি universal)
    fn as_component(&self) -> &dyn Component;

    /// Downcasting-এর জন্য `Any` trait-এ upcast করার ক্লাসিক Rust pattern
    fn as_any(&self) -> &dyn Any;
}

pub struct DatabasePool {
    pub db_name: String,
    pub active_connections: u32,
}

impl Component for DatabasePool {
    fn name(&self) -> &str {
        &self.db_name
    }
}

impl HealthCheckable for DatabasePool {
    fn is_healthy(&self) -> bool {
        self.active_connections > 0
    }

    fn as_component(&self) -> &dyn Component {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// এই ফাংশনটি শুধু Supertrait `&dyn Component` গ্রহণ করে
pub fn log_component_name(comp: &dyn Component) -> String {
    format!("Component registered: {}", comp.name())
}

fn main() {
    let pool = DatabasePool {
        db_name: String::from("users-primary-pg"),
        active_connections: 12,
    };

    // প্রথমে আমাদের হাতে আছে Subtrait object
    let checkable: &dyn HealthCheckable = &pool;
    println!("Healthy? {}", checkable.is_healthy());

    // এখন Upcast করে `&dyn Component` নেওয়া হচ্ছে
    let base_comp: &dyn Component = checkable.as_component();
    println!("{}", log_component_name(base_comp));

    // Downcast ডেমো: `&dyn HealthCheckable` -> `&dyn Any` -> `&DatabasePool`
    if let Some(concrete) = checkable.as_any().downcast_ref::<DatabasePool>() {
        println!("Downcasted connections: {}", concrete.active_connections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upcast_and_downcast() {
        let pool = DatabasePool {
            db_name: String::from("orders-db"),
            active_connections: 0,
        };
        let sub: &dyn HealthCheckable = &pool;
        assert!(!sub.is_healthy());

        let sup: &dyn Component = sub.as_component();
        assert_eq!(log_component_name(sup), "Component registered: orders-db");

        // Downcast back to concrete type
        let concrete = sub.as_any().downcast_ref::<DatabasePool>();
        assert!(concrete.is_some());
        assert_eq!(concrete.unwrap().db_name, "orders-db");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Rust 1.86+ Native Trait Upcasting: আধুনিক Rust-এ `trait Sub: Super` হলে
//    `let sup: &dyn Super = sub;` সরাসরি কাজ করে। কিন্তু `Arc<dyn Sub>` -> `Arc<dyn Super>`
//    বা custom smart pointer-এর ক্ষেত্রে `CoerceUnsized` ও vtable layout-এর গুরুত্ব ইন্টারভিউয়ে আসে।
// 2. `Any` দিয়ে Downcasting: Rust-এ কেবল `'static` lifetime-যুক্ত type-কেই `dyn Any`-তে
//    downcast করা যায় (কারণ TypeId lifetime-agnostic)।
