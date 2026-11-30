//! # 015: Advanced Type Inference & Turbofish (`::<T>`)
//!
//! ## Core Concepts:
//! - Rust Hindley-Milner ঘরানার bidirectional type inference ব্যবহার করে (পরে ব্যবহৃত লাইনের
//!   ওপর ভিত্তি করেও আগের লাইনের টাইপ নির্ণয় করতে পারে!)।
//! - কিন্তু `collect()` বা `parse()` একাধিক টাইপ রিটার্ন করতে পারলে **Turbofish (`::<T>`)** লাগে।

fn main() {
    // 1. Backward Inference: প্রথম লাইনে Vec<_> বলে দিইনি, পরের push থেকে compiler বুঝে নেয়!
    let mut items = Vec::new();
    items.push(42_i32);

    // 2. Turbofish `::<>` — যখন return type ambiguous হয়
    let parsed = "123".parse::<u32>().unwrap();
    let collected = (1..=4).map(|x| x * 2).collect::<Vec<_>>();

    // 3. Fully Qualified Syntax (Disambiguation): দুটি trait-এ একই নামের মেথড থাকলে
    trait Pilot { fn fly(&self) -> &'static str; }
    trait Wizard { fn fly(&self) -> &'static str; }
    struct Human;
    impl Pilot for Human { fn fly(&self) -> &'static str { "Captain speaking" } }
    impl Wizard for Human { fn fly(&self) -> &'static str { "Up!" } }

    let h = Human;
    println!("Parsed: {}, Vec: {:?}", parsed, collected);
    println!("Pilot: {}, Wizard: {}", Pilot::fly(&h), <Human as Wizard>::fly(&h));
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_turbofish_collect() {
        let sum: i32 = ["1", "2", "3"].iter().filter_map(|s| s.parse::<i32>().ok()).sum();
        assert_eq!(sum, 6);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `<Type as Trait>::method(...)` syntax বিশেষত Associated Function (যেখানে `&self` নেই)
//    disambiguate করতে অপরিহার্য!
