//! # 014: Trait Objects (ট্রেইট অবজেক্টস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - একই collection (`Vec<...>`) বা plugin architecture-এ ভিন্ন ভিন্ন concrete টাইপ (যেমন `Button`, `TextBox`, `Slider`)
//!   রাখতে হলে Trait Object (`Box<dyn Trait>` বা `&dyn Trait`) প্রয়োজন হয়।
//!
//! ## Core Concepts:
//! - Trait Object হলো একটি **Fat Pointer** (দুটি word: 1. Data pointer, 2. vtable pointer)।
//! - `dyn Trait` একটি Dynamically Sized Type (DST), তাই একে সরাসরি stack-এ রাখা যায় না;
//!   `&dyn Trait` বা `Box<dyn Trait>` বা `Arc<dyn Trait>` হিসেবে ব্যবহার করতে হয়।

/// UI Component-এর জন্য একটি Trait।
pub trait Drawable {
    fn draw(&self) -> String;
}

pub struct Button {
    pub label: String,
}

impl Drawable for Button {
    fn draw(&self) -> String {
        format!("[Button: {}]", self.label)
    }
}

pub struct SelectBox {
    pub options: Vec<String>,
}

impl Drawable for SelectBox {
    fn draw(&self) -> String {
        format!("[SelectBox: {} options]", self.options.len())
    }
}

/// Heterogeneous collection: একই `Vec`-এ বিভিন্ন টাইপের `Drawable` থাকতে পারে!
pub struct Screen {
    pub components: Vec<Box<dyn Drawable>>,
}

impl Screen {
    pub fn render_all(&self) -> Vec<String> {
        self.components.iter().map(|c| c.draw()).collect()
    }
}

fn main() {
    let screen = Screen {
        components: vec![
            Box::new(Button {
                label: "Submit".into(),
            }),
            Box::new(SelectBox {
                options: vec!["Rust".into(), "Go".into(), "C++".into()],
            }),
        ],
    };

    for rendered in screen.render_all() {
        println!("{}", rendered);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heterogeneous_trait_objects() {
        let items: Vec<Box<dyn Drawable>> = vec![
            Box::new(Button { label: "OK".into() }),
            Box::new(SelectBox { options: vec!["A".into()] }),
        ];
        assert_eq!(items[0].draw(), "[Button: OK]");
        assert_eq!(items[1].draw(), "[SelectBox: 1 options]");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `std::mem::size_of::<&dyn Drawable>()` = 16 bytes (64-bit OS-এ: 8 byte data ptr + 8 byte vtable ptr)।
// 2. Generics (`Vec<T>`) কেবল একটিই concrete type রাখতে পারে; কিন্তু `Vec<Box<dyn Trait>>`
//    runtime-এ ভিন্ন ভিন্ন টাইপ রাখতে দেয়।
