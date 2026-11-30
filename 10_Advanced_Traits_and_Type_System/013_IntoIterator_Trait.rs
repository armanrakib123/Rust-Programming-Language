//! # `IntoIterator` Trait (`std::iter::IntoIterator`)
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর `for x in collection` loop আসলে syntactic sugar, যা ভেতরে `IntoIterator::into_iter`
//!   কল করে!
//! - কোনো custom collection তৈরি করলে সেটিকে `for` loop-এ ব্যবহারযোগ্য করতে তিনটি `IntoIterator`
//!   implementation জানা থাকা দরকার:
//!   1. `impl IntoIterator for MyCol` (owned value move করে: `for x in col`)
//!   2. `impl IntoIterator for &MyCol` (shared borrow: `for x in &col`)
//!   3. `impl IntoIterator for &mut MyCol` (mutable borrow: `for x in &mut col`)
//!
//! Core Concepts:
//! - যেকোনো type যে `Iterator` implement করে, সে blanket impl-এর মাধ্যমে স্বয়ংক্রিয়ভাবে
//!   `IntoIterator`-ও implement করে।
//! - Generic ফাংশনে `I: IntoIterator<Item = T>` নিলে caller `Vec`, array, slice বা custom
//!   collection—সবই পাঠাতে পারে।
//!
//! Time & Space Complexity:
//! - `into_iter()` হলো `O(1)` iterator construction; কোনো copy ছাড়াই ownership বা slice borrow নেয়।

/// একটি Custom Ordered Task Queue যা তিনটি উপায়েই `for` loop সমর্থন করবে।
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskBatch {
    tasks: Vec<String>,
}

impl TaskBatch {
    pub fn new(tasks: Vec<String>) -> Self {
        Self { tasks }
    }
}

/// ১. Owned `IntoIterator`: `TaskBatch` consume করে owned `String` yield করে
impl IntoIterator for TaskBatch {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.tasks.into_iter()
    }
}

/// ২. Shared Reference `IntoIterator`: `&TaskBatch` থেকে `&String` yield করে
impl<'a> IntoIterator for &'a TaskBatch {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.tasks.iter()
    }
}

/// ৩. Mutable Reference `IntoIterator`: `&mut TaskBatch` থেকে `&mut String` yield করে
impl<'a> IntoIterator for &'a mut TaskBatch {
    type Item = &'a mut String;
    type IntoIter = std::slice::IterMut<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.tasks.iter_mut()
    }
}

/// Generic helper যা যেকোনো `IntoIterator<Item = S>` গ্রহণ করে
pub fn join_upper<I, S>(items: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    items
        .into_iter()
        .map(|s| s.as_ref().to_uppercase())
        .collect::<Vec<_>>()
        .join(", ")
}

fn main() {
    let mut batch = TaskBatch::new(vec![String::from("build"), String::from("test")]);

    // &mut TaskBatch এর উপর দিয়ে loop (in-place mutation)
    for task in &mut batch {
        task.push_str("_job");
    }

    // &TaskBatch এর উপর দিয়ে loop (ownership হারায় না!)
    print!("Tasks (borrowed): ");
    for task in &batch {
        print!("{} ", task);
    }
    println!();

    // Owned `TaskBatch` এর উপর দিয়ে loop (ownership consume হয়)
    let summary = join_upper(batch);
    println!("Consumed & uppercased: {}", summary);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_three_into_iter_forms() {
        let mut batch = TaskBatch::new(vec![String::from("a"), String::from("b")]);

        // 1. &mut
        for item in &mut batch {
            item.push('!');
        }
        // 2. &
        let borrowed: Vec<&str> = (&batch).into_iter().map(|s| s.as_str()).collect();
        assert_eq!(borrowed, vec!["a!", "b!"]);

        // 3. owned
        let owned: Vec<String> = batch.into_iter().collect();
        assert_eq!(owned, vec!["a!", "b!"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Move Pitfall in `for` loop: `for x in my_vec` লিখলে `my_vec` move হয়ে যায় এবং
//    লুপের পরে আর ব্যবহার করা যায় না; কেবল পড়ার জন্য সবসময় `for x in &my_vec` লিখুন।
// 2. Library Design: আপনার ফাংশন শুধু iteration করলে `I: IntoIterator` গ্রহণ করুন—এতে
//    caller-কে `.into_iter()` বা `.iter()` আলাদা করে কল করতে হবে না।
