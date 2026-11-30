//! # 017: Thread Pool Implementation (কাস্টম থ্রেড পুল বাস্তবায়ন)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! প্রতিটি incoming network request-এর জন্য নতুন OS thread spawn করলে (1) thread creation overhead
//! থাকে এবং (2) ১০,০০০ concurrent request এলে ১০,০০০ thread তৈরি হয়ে OS scheduler-কে thrash ও
//! RAM শেষ করে ফেলে। **Thread Pool** আগে থেকেই `N`টি worker thread তৈরি করে রাখে এবং একটি shared
//! task queue থেকে কাজ তুলে নিয়ে execute করে — সাথে **Graceful Shutdown** নিশ্চিত করে!
//!
//! ## Core Concepts:
//! - **Worker Lifecycle**: Fixed সংখ্যক long-lived OS threads (`Vec<Worker>`).
//! - **Shared Job Queue**: `Arc<Mutex<mpsc::Receiver<Job>>>` দিয়ে MPSC channel-কে MPMC-তে রূপান্তর।
//! - **Graceful Shutdown via `Drop`**: `Option<mpsc::Sender<Job>>` drop করে চ্যানেল বন্ধ করা এবং
//!   প্রতিটি worker-এ `join()` কল করে চলমান কাজ শেষ হওয়া নিশ্চিত করা।

use std::sync::{mpsc, Arc, Mutex};
use std::thread;

/// যেকোনো `FnOnce() + Send + 'static` closure-কে heap-এ box করে Job হিসেবে রাখা হয়।
type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Self {
        let thread = thread::spawn(move || loop {
            // সাবধান! `let job = receiver.lock().unwrap().recv();` এক লাইনে লিখলে `MutexGuard`
            // পুরো match-এর বাইরে না যাওয়া পর্যন্ত অথবা temporary lifetime rules-এ ঠিক থাকলেও,
            // আলাদা statement-এ `lock()` নিয়ে সাথে সাথে guard drop করাই সবচেয়ে নিরাপদ!
            let message = {
                let lock = receiver.lock().expect("Worker receiver lock poisoned");
                lock.recv()
            }; // `lock` (MutexGuard) এখানেই drop হলো, তাই অন্য worker পরের job নিতে পারবে!

            match message {
                Ok(job) => {
                    job();
                }
                Err(_) => {
                    // Sender drop হয়েছে মানে shutdown শুরু হয়েছে
                    println!("Worker {} shutting down.", id);
                    break;
                }
            }
        });

        Self {
            id,
            thread: Some(thread),
        }
    }
}

/// Production-inspired Fixed-Size Thread Pool।
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    /// নির্দিষ্ট সংখ্যক worker thread দিয়ে ThreadPool তৈরি করে।
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "ThreadPool size must be at least 1");

        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        Self {
            workers,
            sender: Some(sender),
        }
    }

    /// Pool-এ একটি task submit করে।
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        if let Some(ref sender) = self.sender {
            sender.send(job).expect("ThreadPool channel closed");
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // ১. আগে sender drop করতে হবে যাতে `rx.recv()` Err রিটার্ন করে এবং workers loop ভাঙে
        drop(self.sender.take());

        // ২. তারপর সব worker thread-এর চলমান কাজ শেষ হওয়া পর্যন্ত join করতে হবে
        for worker in &mut self.workers {
            if let Some(handle) = worker.thread.take() {
                let _ = handle.join();
            }
        }
    }
}

fn main() {
    let counter = Arc::new(Mutex::new(0));
    {
        let pool = ThreadPool::new(4);
        for i in 0..8 {
            let c = Arc::clone(&counter);
            pool.execute(move || {
                let mut num = c.lock().unwrap();
                *num += i;
            });
        }
    } // এখানে `pool` drop হবে -> সব 8টি job শেষ হয়ে graceful shutdown হবে!

    println!("Sum of 0..8 executed by ThreadPool: {}", *counter.lock().unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_thread_pool_executes_all_jobs_before_drop() {
        let completed = Arc::new(AtomicUsize::new(0));
        {
            let pool = ThreadPool::new(3);
            for _ in 0..20 {
                let c = Arc::clone(&completed);
                pool.execute(move || {
                    c.fetch_add(1, Ordering::SeqCst);
                });
            }
        } // Drop blocks until all 20 jobs complete
        assert_eq!(completed.load(Ordering::SeqCst), 20);
    }

    #[test]
    #[should_panic]
    fn test_zero_size_pool_panics() {
        ThreadPool::new(0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Classic Rust Book Bug: `while let Ok(job) = receiver.lock().unwrap().recv() { job(); }`
//    এখানে `while let`-এর কারণে `MutexGuard` পুরো `job()` চলাকালীন ধরে রাখা হয়! ফলে পুরো Thread Pool
//    ১টি thread-এর মতো sequential হয়ে যায়! আমাদের কোডে `{ lock.recv() }` ব্লকে guard আগে drop করা হয়েছে।
// 2. Box<dyn FnOnce()>: Rust-এ closure-এর নির্দিষ্ট size থাকে না এবং প্রতিটি closure আলাদা type;
//    তাই trait object (`Box<dyn FnOnce() + Send>`) দিয়ে type erasure করতে হয়।
// 3. Real-world crate: Production-এ `rayon` (CPU-bound work-stealing) বা `tokio` (async I/O) ব্যবহৃত হয়।
