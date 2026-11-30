//! # 006: `Drop` Trait and Resource Cleanup (ড্রপ অর্ডার, `mem::drop`, ও `ManuallyDrop`)
//!
//! যখন কোনো ভ্যালু তার owner scope থেকে বের হয়, Rust স্বয়ংক্রিয়ভাবে `Drop::drop(&mut self)` কল করে।
//! এই ফাইলে আমরা দেখব:
//! - Local variables বনাম Struct fields-এর Drop অর্ডার।
//! - `std::mem::drop` কীভাবে আগেভাগে রিসোর্স মুক্ত করে।
//! - `Drop`-এর ভেতর কখনো Panic করা উচিত নয় কেন (Double-panic abort)।
//! - `ManuallyDrop<T>` কখন লাগে।
//!
//! ## Complexity:
//! - `std::mem::drop<T>(_x: T)`: শুধু empty function যা ownership নিয়ে স্কোপ শেষে drop করে — Zero runtime overhead।

use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::rc::Rc;

struct NamedItem {
    name: &'static str,
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl NamedItem {
    fn new(name: &'static str, log: &Rc<RefCell<Vec<&'static str>>>) -> Self {
        Self {
            name,
            log: Rc::clone(log),
        }
    }
}

impl Drop for NamedItem {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

/// Struct-এর ফিল্ডগুলো ঘোষণার ক্রমে (first -> second) drop হয়!
struct ParentStruct {
    first: NamedItem,
    second: NamedItem,
}

impl Drop for ParentStruct {
    fn drop(&mut self) {
        // প্রথমে ParentStruct-এর নিজস্ব drop() চলে, তারপর এর ফিল্ডগুলো (first, then second) drop হয়!
        self.first.log.borrow_mut().push("ParentStruct::drop");
    }
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));

    // ১. Local variables-এর Drop Order: LIFO (b আগে, তারপর a)
    {
        let _a = NamedItem::new("local_a", &log);
        let _b = NamedItem::new("local_b", &log);
    }
    println!("Local Drop Order (LIFO): {:?}", log.borrow());

    // ২. Struct ও এর ফিল্ডগুলোর Drop Order
    log.borrow_mut().clear();
    {
        let _p = ParentStruct {
            first: NamedItem::new("field_first", &log),
            second: NamedItem::new("field_second", &log),
        };
    }
    println!("Struct Drop Order: {:?}", log.borrow());

    // ৩. Early Drop (`std::mem::drop`)
    log.borrow_mut().clear();
    {
        let x = NamedItem::new("early_x", &log);
        let _y = NamedItem::new("later_y", &log);
        drop(x); // এখানে `x` আগেভাগে drop হবে!
        println!("x ড্রপ করার পরপরই লগ: {:?}", log.borrow());
    }
    println!("সবশেষে লগ: {:?}", log.borrow());

    // ৪. ManuallyDrop: Drop স্বয়ংক্রিয়ভাবে চালানো বন্ধ করা (যখন FFI বা বিশেষ drop order দরকার)
    let mut manual = ManuallyDrop::new(NamedItem::new("manual", &log));
    // প্রয়োজনে ম্যানুয়ালি drop করা যায়:
    unsafe {
        ManuallyDrop::drop(&mut manual);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_local_lifo_and_struct_fifo_drop_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        {
            let _a = NamedItem::new("a", &log);
            let _b = NamedItem::new("b", &log);
        }
        assert_eq!(*log.borrow(), vec!["b", "a"]);

        log.borrow_mut().clear();
        {
            let _p = ParentStruct {
                first: NamedItem::new("1", &log),
                second: NamedItem::new("2", &log),
            };
        }
        assert_eq!(*log.borrow(), vec!["ParentStruct::drop", "1", "2"]);
    }

    #[test]
    fn test_std_mem_drop_runs_immediately() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let x = NamedItem::new("x", &log);
        assert!(log.borrow().is_empty());
        drop(x);
        assert_eq!(*log.borrow(), vec!["x"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. `Drop::drop` এর ভেতর `panic!` করা ভয়াবহ ভুল: যদি প্রোগ্রাম ইতিমধ্যেই একটি panic-এর কারণে
//    stack unwinding করতে থাকে এবং তখন আরেকটি `drop()` panic করে, তবে Rust সাথে সাথে প্রসেস **abort** করে দেবে!
// ২. `Copy` এবং `Drop` একই টাইপে একসাথে ইমপ্লিমেন্ট করা যায় না! কারণ `Copy` মানেই trivial bitwise copy,
//    যার কোনো cleanup লজিক থাকতে পারে না।
// ৩. `std::mem::forget(x)` ডেটা drop না করেই লিক করে দেয় (এটি safe Rust!), আর `ManuallyDrop` তার নিরাপদ আধুনিক বিকল্প।
