//! # 004: The `Future` Trait & `Waker` Mechanics (`std::future::Future` ও `Waker`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Node.js বা Python asyncio-এর মতো Rust busy-polling করে না! Rust-এর Executor কেবল তখনই
//! একটি Future-কে আবার `poll()` করে যখন একটি **`Waker`** সিগন্যাল দেয় যে "আমি যে I/O বা Timer-এর
//! জন্য অপেক্ষা করছিলাম তা এখন প্রস্তুত!"। নিজের custom Timer, Async Channel, বা Network Reactor
//! লিখতে `Future` + `Waker` গভীরভাবে বোঝা আবশ্যক।
//!
//! ## Core Concepts:
//! - **`std::future::Future`**:
//!   ```ignore
//!   pub trait Future {
//!       type Output;
//!       fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
//!   }
//!   ```
//! - **`Context` ও `Waker`**: `cx.waker().clone()` করে একটি background thread বা I/O reactor-এ রাখা হয়;
//!   কাজ শেষ হলে `waker.wake()` কল করলে Executor task-টিকে আবার run queue-তে দেয়।
//! - **Spurious Wakeup**: `poll` আবার কল হলেও condition এখনো মিথ্যা হতে পারে, তাই সবসময় state পুনরায় চেক করতে হয়।

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

/// সত্যিকারের OS timer thread ব্যবহার করে লেখা একটি Non-blocking `TimerFuture`।
struct SharedTimerState {
    completed: bool,
    waker: Option<Waker>,
}

pub struct TimerFuture {
    shared_state: Arc<Mutex<SharedTimerState>>,
}

impl TimerFuture {
    pub fn new(duration: Duration) -> Self {
        let shared_state = Arc::new(Mutex::new(SharedTimerState {
            completed: false,
            waker: None,
        }));

        let thread_state = Arc::clone(&shared_state);
        thread::spawn(move || {
            thread::sleep(duration);
            let mut state = thread_state.lock().unwrap();
            state.completed = true;
            // যদি Future ইতোমধ্যে `poll` হয়ে একটি `Waker` রেখে গিয়ে থাকে, তাকে wake করি!
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        });

        Self { shared_state }
    }
}

impl Future for TimerFuture {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self.shared_state.lock().unwrap();
        if state.completed {
            Poll::Ready("Timer Expired!")
        } else {
            // প্রতিবার Pending হলে সর্বশেষ Waker clone করে রাখি (যদি task অন্য executor-এ move হয়!)
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// একটি thread-park ভিত্তিক (Zero-CPU busy-wait ছাড়া!) `CondvarWaker` ও `block_on`।
struct ThreadWaker {
    ready: Mutex<bool>,
    condvar: Condvar,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        let mut ready = self.ready.lock().unwrap();
        *ready = true;
        self.condvar.notify_one();
    }
}

fn park_block_on<F: Future>(mut fut: F) -> F::Output {
    let thread_waker = Arc::new(ThreadWaker {
        ready: Mutex::new(false),
        condvar: Condvar::new(),
    });
    let waker = Waker::from(Arc::clone(&thread_waker));
    let mut cx = Context::from_waker(&waker);
    let mut pinned = unsafe { Pin::new_unchecked(&mut fut) };

    loop {
        if let Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
            return val;
        }
        // `Pending` হলে CPU না পুড়িয়ে Condvar দিয়ে thread sleep (park) করি!
        let mut ready = thread_waker.ready.lock().unwrap();
        while !*ready {
            ready = thread_waker.condvar.wait(ready).unwrap();
        }
        *ready = false;
    }
}

fn main() {
    let start = Instant::now();
    let timer = TimerFuture::new(Duration::from_millis(50));
    let msg = park_block_on(timer);
    println!("{} (elapsed: {:?})", msg, start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timer_future_wakes_and_completes() {
        let start = Instant::now();
        let out = park_block_on(TimerFuture::new(Duration::from_millis(25)));
        assert_eq!(out, "Timer Expired!");
        assert!(start.elapsed() >= Duration::from_millis(20));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Waker Update Rule: একটি Future প্রথমবার Poll A-তে এবং পরে Poll B-তে চলতে পারে; তাই
//    `state.waker = Some(cx.waker().clone())` প্রতিবার `Pending` হওয়ার সময় আপডেট করা জরুরি
//    (অথবা `will_wake` দিয়ে চেক করে)।
// 2. Deadlock Warning: `waker.wake()` কল করার আগে নিজের Mutex lock release করে দেওয়া ভালো,
//    কারণ `wake()` inline-এ executor queue lock নিতে পারে!
// 3. `std::task::Wake` trait (Rust 1.51+): `Arc<MyWaker>` থেকে সরাসরি safe `Waker::from(...)`
//    তৈরি করা যায় — কোনো `unsafe RawWakerVTable` লাগে না!
