//! # 006: RefCell<T> Basics (Runtime Borrow Checking)
//!
//! সাধারণত Rust Compile-time-এ Borrow Rules যাচাই করে। কিন্তু কখনো কখনো প্রোগ্রামের লজিক
//! memory-safe হলেও Borrow Checker compile-time-এ তা প্রমাণ করতে পারে না।
//! `RefCell<T>` single-threaded পরিবেশে Runtime-এ Borrow Rules যাচাই করে এবং প্রয়োজনে
//! immutable reference (`&RefCell<T>`) এর ভেতরে থাকা ডেটা মিউটেট করার সুযোগ দেয়।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Mock objects তৈরি (যেখানে trait method `&self` নেয় কিন্তু টেস্টে call log রেকর্ড করতে হয়)।
//! - Graph/Tree-তে shared state মিউটেট করা।
//!
//! ## Complexity & Safety:
//! - `borrow()` / `borrow_mut()`: O(1) — একটি integer counter (`BorrowFlag`) চেক করে।
//! - লঙ্ঘন হলে Compile error-এর বদলে **Runtime Panic** হয়!

use std::cell::RefCell;

/// একটি Logger trait যা `&self` (immutable) নেয়।
trait MetricsSink {
    fn record(&self, event: &str);
}

/// Unit test-এর জন্য Mock Sink; `&self` মেথডের ভেতর `Vec` আপডেট করতে `RefCell` ব্যবহার করছে।
struct MockMetricsSink {
    events: RefCell<Vec<String>>,
}

impl MockMetricsSink {
    fn new() -> Self {
        Self {
            events: RefCell::new(Vec::new()),
        }
    }

    fn count(&self) -> usize {
        self.events.borrow().len()
    }
}

impl MetricsSink for MockMetricsSink {
    fn record(&self, event: &str) {
        // এখানে `&self` থাকা সত্ত্বেও `borrow_mut()` দিয়ে ভেতরের Vec পরিবর্তন করা হচ্ছে
        self.events.borrow_mut().push(event.to_string());
    }
}

fn process_request(sink: &dyn MetricsSink, user: &str) {
    sink.record(&format!("login:{}", user));
    sink.record(&format!("fetch_profile:{}", user));
}

fn main() {
    let sink = MockMetricsSink::new();
    process_request(&sink, "rahim");
    println!("মোট রেকর্ডকৃত ইভেন্ট: {}", sink.count());
    println!("ইভেন্ট তালিকা: {:?}", sink.events.borrow());

    // Safe non-panicking alternatives: `try_borrow()` ও `try_borrow_mut()`
    let cell = RefCell::new(100);
    {
        let _r1 = cell.borrow();
        let _r2 = cell.borrow(); // একাধিক immutable borrow বৈধ!
        println!("দুটি read borrow চলছে, মান: {}", *_r1);

        // এই অবস্থায় borrow_mut() করলে panic হতো; তাই try_borrow_mut ব্যবহার নিরাপদ
        match cell.try_borrow_mut() {
            Ok(_) => println!("Mutable borrow পাওয়া গেছে"),
            Err(e) => println!("Mutable borrow পাওয়া যায়নি (নিরাপদ হ্যান্ডলিং): {}", e),
        }
    } // _r1 ও _r2 এখানে drop হয়

    // এখন mutable borrow নিরাপদে নেওয়া যাবে
    *cell.borrow_mut() += 50;
    println!("আপডেটেড মান: {}", cell.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_sink_records_via_immutable_ref() {
        let sink = MockMetricsSink::new();
        process_request(&sink, "karim");
        assert_eq!(sink.count(), 2);
        assert_eq!(sink.events.borrow()[0], "login:karim");
    }

    #[test]
    fn test_try_borrow_prevents_panic() {
        let data = RefCell::new(vec![1, 2, 3]);
        let _borrow = data.borrow();
        assert!(data.try_borrow_mut().is_err());
    }

    #[test]
    #[should_panic(expected = "already borrowed")]
    fn test_double_mutable_borrow_panics() {
        let data = RefCell::new(42);
        let _m1 = data.borrow_mut();
        // একই সাথে দ্বিতীয় mutable borrow করলে runtime panic ঘটবে
        let _m2 = data.borrow_mut();
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `RefCell` কোনো magic নয় যা Borrow Rules ভেঙে দেয়—এটি শুধু চেকিং Compile-time থেকে Runtime-এ সরায়।
// ২. সবচেয়ে বড় Pitfall: `let r = cell.borrow_mut();` ধরে রেখে আরেকটি ফাংশন কল করা যেটা আবার `cell.borrow()` করে!
//    সমাধান: `borrow()` / `borrow_mut()`-এর স্কোপ যতটা সম্ভব ছোট রাখুন (যেমন `cell.borrow_mut().push(x);`)।
// ৩. Multi-threaded কোডে `RefCell` ব্যবহার করা যায় না (`!Sync`); সেক্ষেত্রে `Mutex` বা `RwLock` ব্যবহার করতে হয়।
