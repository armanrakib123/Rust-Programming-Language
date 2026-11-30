//! # 012: Lifetime in Methods (মেথড এবং `impl` ব্লকে লাইফটাইম)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! যখন কোনো struct-এর নিজস্ব lifetime `'a` থাকে, তখন তার `impl` ব্লকে কোথায় `'a` লিখতে হবে,
//! কোথায় anonymous lifetime `'_` ব্যবহার করা ভালো, এবং কখন method-এর নিজস্ব নতুন lifetime `'b`
//! যোগ করতে হয়—এগুলো পরিষ্কারভাবে না বুঝলে API design আটকে যায়।
//!
//! ## Core Concepts:
//! - `impl<'a> MyStruct<'a>`: `impl`-এর পর `<'a>` ঘোষণা করতে হয় এবং struct-এর নামের পর ব্যবহার করতে হয়।
//! - **Rule 3 vs Explicit `'a`**: `fn text(&self) -> &str` লিখলে return lifetime `&self`-এর সাথে বাঁধা থাকে;
//!   কিন্তু `fn text(&self) -> &'a str` লিখলে return lifetime struct-এর মূল `'a` ডেটার সাথে বাঁধা থাকে!
//! - **In-band / Anonymous Lifetime `'_`**: আধুনিক Rust-এ `impl MyStruct<'_>` লেখা যায় যখন `'a` নামে রেফার করার দরকার হয় না।

struct Document<'a> {
    title: &'a str,
    body: &'a str,
}

impl<'a> Document<'a> {
    fn new(title: &'a str, body: &'a str) -> Self {
        Self { title, body }
    }

    /// লক্ষ্য করুন: এখানে return type `&'a str` (Rule 3-এর `&self`-এর lifetime নয়)!
    /// এর সুবিধা: `doc` নিজে drop হয়ে গেলেও caller `title` reference-টি ব্যবহার করতে পারবে!
    fn title_detached(&self) -> &'a str {
        self.title
    }

    /// এখানে Elision Rule 3 প্রযোজ্য: output `&str`-এর lifetime `&self`-এর সাথে বাঁধা।
    fn summary_tied_to_self(&self) -> &str {
        self.body
    }

    /// Method-এর নিজস্ব একটি বাড়তি lifetime `'b` থাকা (struct-এর `'a` থেকে আলাদা)।
    fn announce_and_return_title<'b>(&self, prefix: &'b str) -> &'a str {
        println!("{}: {}", prefix, self.body);
        self.title
    }
}

/// Anonymous lifetime `'_` ব্যবহার করে পরিষ্কার `impl` ব্লক।
struct Wrapper<'a>(&'a [i32]);

impl Wrapper<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

fn main() {
    println!("=== 012: Lifetime in Methods ===");
    let raw_title = String::from("System Design Doc");
    let raw_body = String::from("Sharding & Consistent Hashing");

    let saved_title: &str;
    {
        let doc = Document::new(&raw_title, &raw_body);
        println!("Tied summary: {}", doc.summary_tied_to_self());
        let local_prefix = String::from("LOG");
        // `saved_title` পাবে `'a` lifetime (`raw_title`), `doc` বা `local_prefix`-এর নয়!
        saved_title = doc.announce_and_return_title(&local_prefix);
    } // `doc` এখানে drop হয়েছে!
    println!("Detached title after doc dropped: {}", saved_title);

    let nums = [1, 2, 3, 4];
    let w = Wrapper(&nums);
    println!("Wrapper len: {}", w.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detached_vs_tied_lifetime() {
        let t = String::from("Title");
        let b = String::from("Body");
        let extracted;
        {
            let d = Document::new(&t, &b);
            extracted = d.title_detached();
        }
        assert_eq!(extracted, "Title");
    }

    #[test]
    fn test_anonymous_impl_lifetime() {
        let w = Wrapper(&[10, 20]);
        assert_eq!(w.len(), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. দারুণ একটি subtleness: `fn get(&self) -> &str` vs `fn get(&self) -> &'a str`।
//    যদি আপনি `Iterator` বা builder তৈরি করেন যা struct-কে consume বা drop করে reference রাখতে চায়,
//    তবে অবশ্যই `&'a str` ব্যবহার করুন; নইলে `self` drop হওয়ার সাথে সাথে reference অবৈধ হবে!
// 2. `&'a mut self` থেকে সতর্ক থাকুন! `impl<'a> Foo<'a>`-এ কখনোই ভুলে `fn bar(&'a mut self)` লিখবেন না।
//    কারণ তাহলে struct-টি তার পুরো lifetime `'a` ধরেই mutably borrowed হয়ে permanently locked হয়ে যাবে!
