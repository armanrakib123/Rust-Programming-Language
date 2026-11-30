//! # Topic: The `Clone` Trait (`Clone` ট্রেইট ও Explicit Deep Copy)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এ ব্যয়বহুল (Heap allocation বা deep copy) অপারেশন কখনো গোপনে হয় না;
//!   ডেভেলপারকে অবশ্যই `.clone()` লিখে explicit খরচ স্বীকার করতে হয়।
//! - তবে `Rc::clone(&rc)` বা `Arc::clone(&arc)` হলো ব্যতিক্রম — এটি O(1) reference count বাড়ায়।
//!
//! ## Core Concepts:
//! - `.clone()`: Explicit deep copy (নতুন Heap মেমরি বরাদ্দ হতে পারে)।
//! - `.clone_from(&source)`: ইতিমধ্যে allocated buffer reuse করে কপি করে (zero extra allocation সম্ভব!)।
//! - `Copy` বনাম `Clone`: `Copy` হলো implicit O(1) bitwise copy; `Clone` হলো explicit arbitrary copy।

#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub title: String,
    pub tags: Vec<String>,
}

/// `.clone()` দিয়ে আসল ডেটা অক্ষত রেখে স্বাধীন (independent) পরিবর্তন করা।
pub fn create_draft_copy(original: &Document, suffix: &str) -> Document {
    let mut draft = original.clone(); // নতুন Heap memory তৈরি হলো
    draft.title.push_str(suffix);
    draft.tags.push(String::from("draft"));
    draft
}

/// `clone_from` ব্যবহার করে existing String allocation পুনর্ব্যবহার করা (Performance optimization!)।
pub fn update_buffer_reuse(target: &mut String, source: &String) {
    // যদি `target`-এর capacity যথেষ্ট থাকে, `clone_from` নতুন heap allocation না করেই
    // ভেতরের buffer-এ কপি করে! (`*target = source.clone()`-এর চেয়ে দ্রুত)
    target.clone_from(source);
}

fn main() {
    let doc1 = Document {
        title: String::from("System Design Doc"),
        tags: vec![String::from("rust"), String::from("architecture")],
    };

    let doc2 = create_draft_copy(&doc1, " (v2)");
    println!("Original: {:?}", doc1);
    println!("Draft:    {:?}", doc2);

    // `clone_from` buffer reuse demo
    let mut reusable = String::with_capacity(64);
    reusable.push_str("old content");
    let old_ptr = reusable.as_ptr();

    let incoming = String::from("new short content");
    update_buffer_reuse(&mut reusable, &incoming);
    println!("Reused buffer: '{}', same heap ptr?: {}", reusable, old_ptr == reusable.as_ptr());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clone_independence() {
        let orig = Document {
            title: "Spec".into(),
            tags: vec!["v1".into()],
        };
        let draft = create_draft_copy(&orig, " Draft");
        assert_eq!(orig.title, "Spec");
        assert_eq!(orig.tags.len(), 1);
        assert_eq!(draft.title, "Spec Draft");
        assert_eq!(draft.tags.len(), 2);
    }

    #[test]
    fn test_clone_from_reuses_capacity() {
        let mut buf = String::with_capacity(100);
        let ptr_before = buf.as_ptr();
        let src = String::from("updated text");
        update_buffer_reuse(&mut buf, &src);
        assert_eq!(buf, "updated text");
        assert_eq!(buf.as_ptr(), ptr_before);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Over-cloning Anti-Pattern: নতুন Rustacean-রা borrow checker এড়াতে সর্বত্র `.clone()`
//    করে ফেলেন। Hot loop-এ অপ্রয়োজনীয় `.clone()` O(N) heap allocation ঘটায়। আগে `&T` বা
//    slice দিয়ে কাজ করার চেষ্টা করুন।
// 2. `Arc::clone(&x)` Style: Reference-counted pointer (`Rc`/`Arc`) কপি করতে `x.clone()`-এর
//    বদলে `Arc::clone(&x)` লেখা Google/Rust-এ idiomatic, যাতে কোড রিডার বোঝে এটি সস্তা
//    (cheap ref-count increment), deep copy নয়।
// 3. `clone_from`: লুপের ভেতর কোনো `String` বা `Vec` বারবার overwrite করলে `target.clone_from(src)`
//    ব্যবহার করলে অ্যালোকেশন অনেক কমে যায়।
