//! # 004: Unit Structs & Zero-Sized Types (ইউনিট স্ট্রাক্ট ও ZST)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! `struct Marker;`—এমন একটি struct যার কোনো field নেই এবং মেমোরিতে এর আকার **০ বাইট (Zero-Sized Type / ZST)**!
//! শুনতে অদ্ভুত লাগলেও FAANG-স্তরের Type-State Pattern, PhantomData, Trait-based Strategy Dispatch,
//! এবং Error/Sentinel types-এ Unit Struct ব্যাপকভাবে ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! - `std::mem::size_of::<UnitStruct>() == 0` — Runtime-এ কোনো মেমোরি বা CPU instruction লাগে না।
//! - **Strategy Pattern without Heap Allocation**: `Box<dyn Strategy>`-এর বদলে generic `S: Compressor`
//!   হিসেবে unit struct (`struct Zstd; struct Gzip;`) পাস করলে static dispatch + zero memory হয়!
//! - **Type-State Pattern**: Compile-time-এ State Machine যাচাই করতে unit struct (`struct Locked; struct Unlocked;`) ব্যবহৃত হয়।

use std::marker::PhantomData;

/// Unit Structs as Compile-Time Strategies (0 bytes!)
struct JsonFormatter;
struct CsvFormatter;

trait Formatter {
    fn format_pair(key: &str, value: &str) -> String;
}

impl Formatter for JsonFormatter {
    fn format_pair(key: &str, value: &str) -> String {
        format!(r#"{{"{}": "{}"}}"#, key, value)
    }
}

impl Formatter for CsvFormatter {
    fn format_pair(key: &str, value: &str) -> String {
        format!("{},{}", key, value)
    }
}

fn render_with<F: Formatter>(k: &str, v: &str) -> String {
    F::format_pair(k, v)
}

/// Type-State Pattern: Unit Structs (`Draft`, `Published`) দিয়ে compile-time state enforcement!
struct Draft;
struct Published;

struct Article<State> {
    title: String,
    _state: PhantomData<State>, // 0-byte marker: compiler-কে বলে `State` টাইপটি ব্যবহৃত হচ্ছে
}

impl Article<Draft> {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            _state: PhantomData,
        }
    }

    /// কেবল `Draft` অবস্থাতেই `publish()` কল করা যাবে!
    fn publish(self) -> Article<Published> {
        Article {
            title: self.title,
            _state: PhantomData,
        }
    }
}

impl Article<Published> {
    /// কেবল `Published` অবস্থাতেই `serve_to_users()` কল করা যাবে!
    fn serve_to_users(&self) -> String {
        format!("Serving live article: {}", self.title)
    }
}

fn main() {
    println!("=== 004: Unit Structs & ZST ===");
    println!("Size of JsonFormatter: {} bytes", std::mem::size_of::<JsonFormatter>());
    println!("Size of Article<Draft> vs String: {} vs {} bytes",
        std::mem::size_of::<Article<Draft>>(),
        std::mem::size_of::<String>()
    );

    println!("JSON: {}", render_with::<JsonFormatter>("status", "ok"));
    println!("CSV : {}", render_with::<CsvFormatter>("status", "ok"));

    let draft = Article::new("Rust Zero-Sized Types");
    // `draft.serve_to_users()` এখানে compile হবে না! (Compile-time state safety)
    let live = draft.publish();
    println!("{}", live.serve_to_users());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zst_size_is_zero() {
        assert_eq!(std::mem::size_of::<JsonFormatter>(), 0);
        assert_eq!(std::mem::size_of::<Draft>(), 0);
        assert_eq!(
            std::mem::size_of::<Article<Draft>>(),
            std::mem::size_of::<String>()
        );
    }

    #[test]
    fn test_type_state_and_strategy() {
        assert_eq!(render_with::<CsvFormatter>("a", "1"), "a,1");
        let pub_art = Article::new("Spec").publish();
        assert_eq!(pub_art.serve_to_users(), "Serving live article: Spec");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. ZST Optimization in `std`: `HashSet<T>` আসলে `HashMap<T, ()>`—যেখানে value হলো `()` (একটি 0-byte ZST)!
//    তাই `HashSet` আলাদা কোনো value memory ব্যবহার করে না।
// 2. Type-State Pattern (Unit Struct + `PhantomData`) embedded systems, database query builders, ও
//    cryptographic handshake API-তে ব্যবহৃত হয় যাতে ভুল ক্রমে ফাংশন কল করা compile-time-এ অসম্ভব হয়।
