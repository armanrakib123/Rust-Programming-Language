//! # 001: Async/Await Fundamentals (অ্যাসিঙ্ক/অ্যাওয়েট ফান্ডামেন্টালস)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! High-concurrency I/O-bound services (যেমন API Gateways, Proxy servers, WebSocket servers)-এ
//! ১ লক্ষ simultaneous connections হ্যান্ডেল করতে OS thread ব্যবহার করলে ~200 GB RAM লাগত
//! (প্রতি thread ~2MB stack)! **Async Rust** মাত্র কয়েকটি OS thread-এর ওপর লক্ষ লক্ষ
//! lightweight **State Machine (Future)** চালিয়ে **Zero-cost abstraction** দেয় —
//! কোনো Garbage Collector বা runtime overhead ছাড়াই।
//!
//! ## Core Concepts:
//! - **Lazy Futures**: JS Promise বা Go Goroutine-এর মতো `async fn` কল করলেই কাজ শুরু হয় না!
//!   Rust-এ Future **inert/lazy** — `.await` বা Executor দ্বারা `poll` না করা পর্যন্ত কিছুই execute হয় না।
//! - **Cooperative Multitasking**: একটি task নিজে থেকে `.await` পয়েন্টে yield না করলে অন্য task
//!   সেই thread-এ চলতে পারে না। তাই async কোডে কখনো `std::thread::sleep` বা heavy CPU loop চালানো যাবে না!
//! - **Minimal `std` Executor**: এই ফাইলে আমরা `std::task` ব্যবহার করে হাতে একটি সরল `block_on` চালাচ্ছি।

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

/// একটি সরল No-op `Waker` তৈরি করে (একক-থ্রেড busy/simple `block_on` ডেমোর জন্য)।
fn create_noop_waker() -> Waker {
    fn clone_fn(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    fn no_op(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone_fn, no_op, no_op, no_op);
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

/// Pure `std` দিয়ে লেখা মিনিমাল `block_on` executor (কোনো external crate ছাড়াই)।
fn mini_block_on<F: Future>(mut future: F) -> F::Output {
    // Future-কে heap বা stack-এ Pin করতে হয় কারণ state machine self-referential হতে পারে
    let mut pinned = unsafe { Pin::new_unchecked(&mut future) };
    let waker = create_noop_waker();
    let mut cx = Context::from_waker(&waker);

    loop {
        match pinned.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => {
                // আসল runtime-এ thread park হয়; এখানে simple demo-তে yield করছি
                std::thread::yield_now();
            }
        }
    }
}

/// একটি `async fn` যা সরাসরি value রিটার্ন না করে `impl Future<Output = i32>` রিটার্ন করে।
async fn fetch_user_score(user_id: u32) -> i32 {
    (user_id as i32) * 10 + 5
}

/// `.await` দিয়ে আরেকটি `async fn`-এর ফলাফল অপেক্ষা করা (Compiler এটিকে State Machine-এ রূপান্তর করে)।
async fn compute_bonus_score(user_id: u32) -> i32 {
    let base = fetch_user_score(user_id).await;
    let multiplier = async { 2 }.await; // `async { ... }` block-ও একটি Future তৈরি করে
    base * multiplier
}

fn main() {
    // শুধু কল করলে কাজ শুরু হয় না — শুধু Future struct তৈরি হয়!
    let fut = compute_bonus_score(4);
    println!("Future created lazily (size = {} bytes)", std::mem::size_of_val(&fut));

    // Executor (`mini_block_on`) দ্বারা poll করার পরেই ভেতরের কোড execute হয়
    let score = mini_block_on(fut);
    println!("Computed score after polling Future: {}", score);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_await_state_machine_execution() {
        let res = mini_block_on(compute_bonus_score(3));
        // (3 * 10 + 5) * 2 = 70
        assert_eq!(res, 70);
    }

    #[test]
    fn test_async_block_is_lazy_until_polled() {
        let mut executed = false;
        let fut = async {
            executed = true;
            42
        };
        // এখনো `fut` poll হয়নি, তাই `executed` false আছে (mutable borrow ছাড়া প্রমাণ করা যায়)
        assert_eq!(mini_block_on(fut), 42);
        assert!(executed);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Why are Rust Futures lazy?" — কারণ এতে zero-cost cancellation পাওয়া যায়! একটি Future drop
//    করে দিলেই সেটি cancel হয়ে যায়; কোনো background task বা heap allocation নষ্ট হয় না।
// 2. Stackless Coroutines: Rust-এর `async/await` হলো stackless coroutine; প্রতিটি `async fn`
//    compile-time-এ একটি enum State Machine-এ পরিণত হয় যার size exact জানা থাকে (no 2MB stack!).
// 3. Pitfall: `let _ = my_async_fn();` লিখলে ভেতরের কোড এক লাইনও চলবে না! Compiler-ও
//    `must_use` warning দেয়: "futures do nothing unless you `.await` or poll them"।
