//! # 005: Async Runtime Concepts — Executor & Task Queue Architecture
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! অন্যান্য ভাষা (Go, Java, JS)-এ runtime বিল্ট-ইন থাকে, কিন্তু Rust-এ **std library-তে কোনো async runtime নেই**!
//! কেন? যাতে embedded systems (no-alloc), game engines, এবং web servers (Tokio/smol/async-std)
//! প্রত্যেকে নিজেদের প্রয়োজন অনুযায়ী runtime বেছে নিতে পারে।
//! একজন Staff Rust Engineer-এর জানা উচিত কীভাবে **Task Queue**, **Executor**, এবং **Reactor**
//! একসাথে কাজ করে concurrent Futures চালায়।
//!
//! ## Core Concepts:
//! - **Executor**: Ready task-গুলোর queue থেকে Task তুলে `poll()` করে।
//! - **Task**: Heap-allocated `Pin<Box<dyn Future<Output = ()> + Send>>` + `Arc<Mutex<...>>`।
//! - **Reactor**: OS epoll/kqueue/IOCP থেকে I/O event শুনে সংশ্লিষ্ট `Waker::wake()` কল করে,
//!   যা Task-কে আবার Executor-এর Ready Queue-তে পাঠিয়ে দেয়!

use std::future::Future;
use std::pin::Pin;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

/// একটি Spawned Async Task যা Executor-এর Queue-তে বসে থাকে এবং `Wake` হলে আবার নিজেকে enqueue করে।
struct Task {
    future: Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>,
    task_sender: SyncSender<Arc<Task>>,
}

impl Wake for Task {
    /// যখন কোনো Future `Pending` থেকে ready হয়, `wake()` এই Task-কে আবার Executor queue-তে পাঠায়!
    fn wake(self: Arc<Self>) {
        let _ = self.task_sender.send(Arc::clone(&self));
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let _ = self.task_sender.send(Arc::clone(self));
    }
}

/// Task spawn করার জন্য `Spawner` handle (যেমন `tokio::spawn`)।
#[derive(Clone)]
struct Spawner {
    task_sender: SyncSender<Arc<Task>>,
}

impl Spawner {
    fn spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let task = Arc::new(Task {
            future: Mutex::new(Some(Box::pin(future))),
            task_sender: self.task_sender.clone(),
        });
        // প্রথমবার poll হওয়ার জন্য queue-তে পাঠাচ্ছি
        self.task_sender.send(task).expect("Executor queue full or dropped");
    }
}

/// মিনিমাল Single-threaded Cooperative Executor।
struct MiniExecutor {
    ready_queue: Receiver<Arc<Task>>,
}

impl MiniExecutor {
    fn run(&self) {
        // সব Spawner ও Task drop না হওয়া পর্যন্ত Ready Queue থেকে task নিয়ে poll করে
        while let Ok(task) = self.ready_queue.recv() {
            let mut future_slot = task.future.lock().unwrap();
            if let Some(mut future) = future_slot.take() {
                let waker = Waker::from(Arc::clone(&task));
                let mut cx = Context::from_waker(&waker);
                if future.as_mut().poll(&mut cx).is_pending() {
                    // কাজ শেষ হয়নি, তাই ভবিষ্যতে আবার poll করার জন্য সংরক্ষণ করি
                    *future_slot = Some(future);
                }
            }
        }
    }
}

fn new_executor_and_spawner() -> (MiniExecutor, Spawner) {
    let (tx, rx) = mpsc::sync_channel(1024);
    (MiniExecutor { ready_queue: rx }, Spawner { task_sender: tx })
}

/// একটি সরল async yield helper (একবার `Pending` হয়ে নিজেকে আবার wake করে)।
struct YieldOnce(bool);
impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn main() {
    let (executor, spawner) = new_executor_and_spawner();
    let log = Arc::new(Mutex::new(Vec::new()));

    let log1 = Arc::clone(&log);
    spawner.spawn(async move {
        log1.lock().unwrap().push("Task A: Step 1");
        YieldOnce(false).await; // এখানে yield করলে Task B চলার সুযোগ পাবে!
        log1.lock().unwrap().push("Task A: Step 2");
    });

    let log2 = Arc::clone(&log);
    spawner.spawn(async move {
        log2.lock().unwrap().push("Task B: Step 1");
        YieldOnce(false).await;
        log2.lock().unwrap().push("Task B: Step 2");
    });

    // মূল spawner drop না করলে executor বুঝবে না যে আর কোনো নতুন task আসবে না!
    drop(spawner);
    executor.run();

    println!("Interleaved Cooperative Execution Order: {:?}", *log.lock().unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mini_executor_interleaves_concurrent_tasks() {
        let (executor, spawner) = new_executor_and_spawner();
        let events = Arc::new(Mutex::new(Vec::new()));

        let e1 = Arc::clone(&events);
        spawner.spawn(async move {
            e1.lock().unwrap().push("A1");
            YieldOnce(false).await;
            e1.lock().unwrap().push("A2");
        });

        let e2 = Arc::clone(&events);
        spawner.spawn(async move {
            e2.lock().unwrap().push("B1");
            YieldOnce(false).await;
            e2.lock().unwrap().push("B2");
        });

        drop(spawner);
        executor.run();

        let recorded = events.lock().unwrap();
        assert_eq!(recorded.len(), 4);
        // Task A yield করার পর Task B-এর Step 1 চলে (Cooperative interleaving!)
        assert_eq!(*recorded, vec!["A1", "B1", "A2", "B2"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Deadlock Risk in `Task::poll`: খেয়াল করুন আমরা `future_slot.take()` করে `MutexGuard` ধরে
//    রেখেই `poll()` করেছি — কিন্তু যদি `poll()`-এর ভেতরই `wake_by_ref()` কল হয় এবং তা blocking send করে,
//    অথবা একই thread-এ আবার `task.future.lock()` নিতে চায়, তবে deadlock হতে পারে! Real Tokio-তে
//    lock-free atomic state machine দিয়ে এটি এড়ানো হয়।
// 2. Blocking in Async: যদি কোনো Task-এ `thread::sleep` বা blocking syscall চলে, তবে পুরো
//    executor thread আটকে যাবে এবং বাকি ১০,০০০ task starve করবে!
