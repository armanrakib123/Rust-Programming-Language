//! # 018: Work-Stealing Concepts (ওয়ার্ক-স্টিলিং কনসেপ্ট ও ডেমো)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! সাধারণ Global-Queue Thread Pool-এ দুটি বড় সমস্যা আছে:
//! (১) সব worker একটিই `Mutex<Queue>`-এর জন্য লড়াই করে (High Lock Contention)।
//! (২) এক worker বড় কাজ পেলে অন্যরা বসে থাকে না, কিন্তু imbalanced workloads-এ cache locality নষ্ট হয়।
//! **Work-Stealing** (যা Go scheduler, Tokio runtime, এবং Rayon-এ ব্যবহৃত হয়)-এ প্রতিটি worker-এর
//! নিজস্ব local Deque থাকে। নিজের queue খালি হলে সে অন্য busy worker-এর queue-এর **অন্য প্রান্ত**
//! থেকে কাজ চুরি (steal) করে!
//!
//! ## Core Concepts:
//! - **LIFO Local Pop / Push**: নিজের worker নিজের queue-এর back (bottom) থেকে push/pop করে
//!   (তাজা ডেটা CPU L1/L2 cache-এ গরম থাকে!)।
//! - **FIFO Steal**: চোর (idle worker) অন্যের queue-এর front (top) থেকে steal করে (বড় subtree/task পাওয়া যায়
//!   এবং দুই প্রান্ত আলাদা হওয়ায় contention কম হয়)।

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
struct Task {
    id: usize,
    cost: u64,
}

/// শিক্ষামূলক Work-Stealing Worker Queue (Local LIFO, Remote FIFO steal)।
/// Production-এ `crossbeam-deque` Lock-free Chase-Lev deque ব্যবহার করে।
struct WorkStealingScheduler {
    queues: Vec<Mutex<VecDeque<Task>>>,
    remaining_tasks: AtomicUsize,
}

impl WorkStealingScheduler {
    fn new(num_workers: usize) -> Self {
        let queues = (0..num_workers)
            .map(|_| Mutex::new(VecDeque::new()))
            .collect();
        Self {
            queues,
            remaining_tasks: AtomicUsize::new(0),
        }
    }

    fn push_to_worker(&self, worker_id: usize, task: Task) {
        self.remaining_tasks.fetch_add(1, Ordering::Release);
        self.queues[worker_id].lock().unwrap().push_back(task);
    }

    /// নিজস্ব queue থেকে LIFO (back) নেয়; খালি হলে অন্য worker থেকে FIFO (front) steal করে।
    fn pop_or_steal(&self, my_id: usize) -> Option<(Task, bool)> {
        // ১. আগে নিজের local queue-এর back থেকে নেওয়ার চেষ্টা (Cache locality!)
        if let Some(task) = self.queues[my_id].lock().unwrap().pop_back() {
            return Some((task, false)); // false = নিজের কাজ
        }

        // ২. নিজের queue খালি! অন্য worker-দের queue থেকে steal করার চেষ্টা
        let n = self.queues.len();
        for offset in 1..n {
            let victim = (my_id + offset) % n;
            // `try_lock` ব্যবহার করি যাতে busy victim-এর ওপর block না হয়ে অন্য victim খুঁজতে পারি
            if let Ok(mut q) = self.queues[victim].try_lock() {
                if let Some(stolen) = q.pop_front() {
                    return Some((stolen, true)); // true = stolen!
                }
            }
        }
        None
    }

    fn mark_done(&self) {
        self.remaining_tasks.fetch_sub(1, Ordering::Release);
    }

    fn has_remaining(&self) -> bool {
        self.remaining_tasks.load(Ordering::Acquire) > 0
    }
}

fn run_work_stealing_demo() -> (usize, usize) {
    let workers = 3;
    let scheduler = Arc::new(WorkStealingScheduler::new(workers));

    // ইচ্ছাকৃতভাবে সব 12টি কাজ শুধু Worker 0-এর queue-তে দিচ্ছি (Imbalanced Load!)
    for id in 0..12 {
        scheduler.push_to_worker(0, Task { id, cost: (id as u64 % 3) + 1 });
    }

    let total_executed = Arc::new(AtomicUsize::new(0));
    let total_stolen = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();

    for id in 0..workers {
        let sched = Arc::clone(&scheduler);
        let exec = Arc::clone(&total_executed);
        let stolen = Arc::clone(&total_stolen);

        handles.push(thread::spawn(move || {
            while sched.has_remaining() {
                if let Some((task, was_stolen)) = sched.pop_or_steal(id) {
                    let _work = task.cost * 10; // Simulated work
                    exec.fetch_add(1, Ordering::Relaxed);
                    if was_stolen {
                        stolen.fetch_add(1, Ordering::Relaxed);
                    }
                    sched.mark_done();
                } else {
                    thread::yield_now();
                }
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    (
        total_executed.load(Ordering::SeqCst),
        total_stolen.load(Ordering::SeqCst),
    )
}

fn main() {
    let (executed, stolen) = run_work_stealing_demo();
    println!(
        "Work-Stealing complete! Total executed: {}, Tasks stolen by idle workers: {}",
        executed, stolen
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_tasks_completed_even_with_skewed_initial_load() {
        let (executed, _stolen) = run_work_stealing_demo();
        assert_eq!(executed, 12);
    }

    #[test]
    fn test_local_lifo_and_remote_fifo_order() {
        let sched = WorkStealingScheduler::new(2);
        sched.push_to_worker(0, Task { id: 1, cost: 1 });
        sched.push_to_worker(0, Task { id: 2, cost: 1 });
        sched.push_to_worker(0, Task { id: 3, cost: 1 });

        // Worker 1 steal করলে FIFO (front) অর্থাৎ id=1 পাবে
        let (stolen, is_stolen) = sched.pop_or_steal(1).unwrap();
        assert!(is_stolen);
        assert_eq!(stolen.id, 1);

        // Worker 0 pop করলে LIFO (back) অর্থাৎ id=3 পাবে
        let (local, is_stolen_local) = sched.pop_or_steal(0).unwrap();
        assert!(!is_stolen_local);
        assert_eq!(local.id, 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Why LIFO local & FIFO steal? Recursive divide-and-conquer (যেমন parallel quicksort)-এ
//    queue-এর front-এ থাকা task-গুলো বড় subproblem হয় (একবার steal করলেই অনেক কাজ পাওয়া যায়),
//    আর back-এ থাকা task-গুলো সদ্য তৈরি ছোট কাজ যার ডেটা CPU cache-এ এখনো তাজা আছে!
// 2. Chase-Lev Deque: Production-এ `Mutex<VecDeque>`-এর বদলে wait-free/lock-free Chase-Lev deque
//    ব্যবহার করা হয় যাতে local push/pop-এ কোনো mutex lock-ই না লাগে।
