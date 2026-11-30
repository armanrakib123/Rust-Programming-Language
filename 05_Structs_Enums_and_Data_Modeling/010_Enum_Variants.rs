//! # 010: Enum Variants & Memory Layout (ইনাম ভ্যারিয়েন্ট ও মেমোরি অপ্টিমাইজেশন)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Rust-এ একটি enum-এর সবগুলো variant একই ধরনের হতে হয় না—কোনো variant unit-like হতে পারে,
//! কোনোটি tuple-like, আবার কোনোটি struct-like! তবে system engineer হিসেবে আপনাকে জানতে হবে
//! কীভাবে compiler মেমোরিতে enum রাখে (Tag + Largest Variant Payload) এবং কীভাবে **Niche Optimization**
//! কাজ করে।
//!
//! ## Core Concepts:
//! - **3 ধরনের Variant**: Unit (`Quit`), Tuple (`Move(i32, i32)`), Struct (`Resize { w: u32, h: u32 }`)।
//! - **Size of an Enum**: `discriminant (tag) + size of largest variant (+ alignment padding)`।
//! - **Pitfall**: যদি একটি variant খুব বড় হয় (যেমন `[u8; 4096]`) এবং বাকিগুলো ছোট হয়, তবে প্রতিটি
//!   ছোট variant-ও মেমোরিতে 4096+ bytes জায়গা নেবে! সমাধান: বড় variant-কে `Box<LargeData>`-এ রাখা।

#[derive(Debug, PartialEq)]
enum UiEvent {
    Quit,                              // Unit variant (0 payload)
    KeyPress(char),                    // Tuple variant (1 value)
    Click { x: i32, y: i32 },          // Struct variant (named fields)
    PasteText(String),                 // Heap-backed String (24 bytes on 64-bit)
}

/// একটি বড় payload variant-কে `Box` না করলে পুরো enum-এর সাইজ বেড়ে যায়।
#[allow(dead_code)]
enum UnboxedMessage {
    Ping,
    BulkPayload([u8; 1024]), // প্রতিটি `Ping`-ও মেমোরিতে 1KB+ নেবে!
}

#[allow(dead_code)]
enum BoxedMessage {
    Ping,
    BulkPayload(Box<[u8; 1024]>), // মাত্র 8-byte pointer + 8-byte tag!
}

fn handle_event(ev: &UiEvent) -> String {
    match ev {
        UiEvent::Quit => String::from("Shutting down UI"),
        UiEvent::KeyPress(c) => format!("Pressed key '{}'", c),
        UiEvent::Click { x, y } => format!("Clicked at ({}, {})", x, y),
        UiEvent::PasteText(s) => format!("Pasted {} chars", s.len()),
    }
}

fn main() {
    println!("=== 010: Enum Variants & Memory Layout ===");

    let events = [
        UiEvent::Click { x: 120, y: 340 },
        UiEvent::KeyPress('R'),
        UiEvent::PasteText(String::from("FAANG Rust")),
        UiEvent::Quit,
    ];

    for e in &events {
        println!("{}", handle_event(e));
    }

    println!(
        "Size of UnboxedMessage: {} bytes | Size of BoxedMessage: {} bytes",
        std::mem::size_of::<UnboxedMessage>(),
        std::mem::size_of::<BoxedMessage>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_event_variants() {
        assert_eq!(handle_event(&UiEvent::Quit), "Shutting down UI");
        assert_eq!(handle_event(&UiEvent::Click { x: 1, y: 2 }), "Clicked at (1, 2)");
    }

    #[test]
    fn test_boxed_variant_saves_stack_space() {
        assert!(std::mem::size_of::<BoxedMessage>() < 32);
        assert!(std::mem::size_of::<UnboxedMessage>() >= 1024);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Clippy lint `large_enum_variant`: Production Rust CI-তে যদি কোনো enum variant অন্য
//    variant-গুলোর চেয়ে অনেক বড় হয়, তবে Clippy সতর্ক করে `Box<...>` ব্যবহার করতে বলে—
//    নইলে stack overflow বা `Vec<Enum>`-এ প্রচুর memory waste হয়।
// 2. Niche Optimization: `Option<&T>` বা `Option<NonZeroU64>`-এর সাইজ `usize`-এর সমান (8 bytes),
//    কারণ `0` (null pointer)-কে `None` হিসেবে ব্যবহার করে Rust আলাদা tag byte বাঁচায়!
