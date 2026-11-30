//! # 004: Resource Acquisition and Release (রিসোর্স অধিগ্রহণ ও মুক্তি চক্র)
//!
//! মেমরি ছাড়াও একটি প্রোগ্রাম নানা ধরনের সীমিত সিস্টেম রিসোর্স ব্যবহার করে:
//! File descriptors (Sockets, Files), Database connections, OS Threads, GPU Buffers, এবং Locks।
//! যদি রিসোর্স acquire করার পর কোনো early return, error (`?`), বা panic-এর কারণে release বাদ পড়ে,
//! তবে Resource Leak ঘটে (যেমন `EMFILE: Too many open files`)।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Leak-proof resource lifecycle নিশ্চিত করা: Acquire -> Use -> Deterministic Release।
//! - Panic safety (Unwinding-এর সময়ও রিসোর্স যেন অবশ্যই মুক্ত হয়)।

use std::cell::RefCell;
use std::rc::Rc;

/// সিস্টেমে খোলা রিসোর্স ট্র্যাক করার সিমুলেটেড পুল।
#[derive(Debug, Default)]
struct ResourcePool {
    max_slots: usize,
    active_ids: Vec<u32>,
}

impl ResourcePool {
    fn new(max_slots: usize) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            max_slots,
            active_ids: Vec::new(),
        }))
    }

    fn active_count(&self) -> usize {
        self.active_ids.len()
    }
}

/// একটি হ্যান্ডেল যা তৈরি হলেই পুল থেকে স্লট নেয়, এবং ড্রপ হলেই পুলকে স্লট ফিরিয়ে দেয়।
struct PooledHandle {
    id: u32,
    pool: Rc<RefCell<ResourcePool>>,
}

impl PooledHandle {
    fn acquire(pool: &Rc<RefCell<ResourcePool>>, id: u32) -> Result<Self, &'static str> {
        let mut p = pool.borrow_mut();
        if p.active_ids.len() >= p.max_slots {
            return Err("রিসোর্স পুল পূর্ণ (Exhausted)");
        }
        p.active_ids.push(id);
        Ok(Self {
            id,
            pool: Rc::clone(pool),
        })
    }

    fn id(&self) -> u32 {
        self.id
    }
}

impl Drop for PooledHandle {
    fn drop(&mut self) {
        let mut p = self.pool.borrow_mut();
        p.active_ids.retain(|&x| x != self.id);
    }
}

/// কাজ করার মাঝপথে Error (`?`) রিটার্ন হলেও `PooledHandle` স্বয়ংক্রিয়ভাবে release হবে!
fn run_fallible_task(pool: &Rc<RefCell<ResourcePool>>, id: u32, should_fail: bool) -> Result<(), &'static str> {
    let handle = PooledHandle::acquire(pool, id)?;
    if should_fail {
        // এখানে কোনো manual release() কল করার দরকার নেই! Early return-এও Drop চলবে।
        return Err("টাস্কে ত্রুটি ঘটেছে");
    }
    println!("রিসোর্স #{} সফলভাবে কাজ শেষ করেছে", handle.id());
    Ok(())
}

fn main() {
    let pool = ResourcePool::new(2);

    let _ = run_fallible_task(&pool, 1, false);
    let err = run_fallible_task(&pool, 2, true);
    println!("Fallible task ফলাফল: {:?}", err);
    println!("Error-এর পরও পুলের active count: {}", pool.borrow().active_count());

    // পুল সীমা (২টি স্লট) যাচাই
    let h1 = PooledHandle::acquire(&pool, 10).unwrap();
    let h2 = PooledHandle::acquire(&pool, 11).unwrap();
    assert!(PooledHandle::acquire(&pool, 12).is_err());
    println!("দুটি হ্যান্ডেল সক্রিয়: {}, {}", h1.id(), h2.id());

    drop(h1);
    // একটি ছাড়া মাত্রই নতুন হ্যান্ডেল নেওয়া যাচ্ছে!
    let h3 = PooledHandle::acquire(&pool, 12).unwrap();
    println!("h1 ড্রপের পর h3 অধিগ্রহণ সফল: {}", h3.id());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_released_on_early_error_return() {
        let pool = ResourcePool::new(1);
        assert!(run_fallible_task(&pool, 1, true).is_err());
        // রিসোর্স মুক্ত না হলে পরের কল ব্যর্থ হতো
        assert_eq!(pool.borrow().active_count(), 0);
        assert!(run_fallible_task(&pool, 2, false).is_ok());
    }

    #[test]
    fn test_pool_capacity_enforced() {
        let pool = ResourcePool::new(2);
        let _a = PooledHandle::acquire(&pool, 1).unwrap();
        let _b = PooledHandle::acquire(&pool, 2).unwrap();
        assert!(PooledHandle::acquire(&pool, 3).is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Go-তে `defer` বা Java/Python-এ `try-finally` / `with` ব্যবহার করতে হয় এবং ডেভেলপার ভুলে গেলে leak হয়;
//    Rust-এ Resource-কে একটি Wrapper Type-এ বেঁধে `Drop` ইমপ্লিমেন্ট করলে caller ভুলে গেলেও release বাধ্যতামূলক!
// ২. ব্যতিক্রম: যদি রিসোর্স release করার সময় error হ্যান্ডলিং দরকার হয় (যেমন `File::sync_all()` বা `flush()`),
//    তবে `Drop`-এ error ignore না করে একটি explicit `close(self) -> Result<()>` মেথডও রাখা উচিত।
