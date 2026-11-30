//! # 003: Futures Basics & Combinators (`Poll`, State Transitions ও `Pin`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! `.await` কীভাবে কাজ করে তা না বুঝলে custom async drivers, timeouts, retries, অথবা
//! `Pin` সম্পর্কিত compiler errors debug করা অসম্ভব। প্রতিটি `Future` আসলে একটি
//! **State Machine** যার প্রতিটি `.await` একটি State-এ রূপান্তরিত হয়।
//!
//! ## Core Concepts:
//! - **`Poll<T>`**: দুটি variant — `Poll::Pending` (এখনো প্রস্তুত নয়, পরে আবার poll করো)
//!   এবং `Poll::Ready(T)` (কাজ শেষ, ফলাফল নাও)।
//! - **State Machine Mental Model**: একটি Future শুরুতে `Init` state-এ থাকে, তারপর `Waiting`,
//!   এবং শেষে `Done` state-এ যায়। `Ready` রিটার্ন করার পর Future-কে আবার poll করা উচিত নয়!
//! - **Combinator Pattern**: এক Future-কে wrap করে নতুন Future (যেমন `MapFuture`) তৈরি করা।

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

/// একটি দুই-ধাপের (two-step) manual Future যা State Machine-এর অভ্যন্তরীণ রূপ দেখায়।
enum CountdownState {
    Counting(u8),
    Finished,
}

struct CountdownFuture {
    state: CountdownState,
}

impl CountdownFuture {
    fn new(start: u8) -> Self {
        Self {
            state: CountdownState::Counting(start),
        }
    }
}

impl Future for CountdownFuture {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match self.state {
            CountdownState::Counting(0) => {
                self.state = CountdownState::Finished;
                Poll::Ready("Liftoff!")
            }
            CountdownState::Counting(n) => {
                println!("  [CountdownFuture] tick: {}", n);
                self.state = CountdownState::Counting(n - 1);
                // যেহেতু আমরা পরের ধাপে যাওয়ার জন্য প্রস্তুত, তাই executor-কে আবার wake করি
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            CountdownState::Finished => {
                panic!("Future polled after completion!")
            }
        }
    }
}

/// Custom Future Combinator: যেকোনো Future `F`-এর output-কে `fn(F::Output) -> U` দিয়ে রূপান্তর করে।
struct MapFuture<F, Func> {
    future: F,
    mapper: Option<Func>,
}

impl<F, Func, U> Future for MapFuture<F, Func>
where
    F: Future,
    Func: FnOnce(F::Output) -> U,
{
    type Output = U;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // SAFETY: আমরা `future`-কে move করছি না এবং `mapper` Unpin-এর মতো take করছি;
        // এখানে `Pin::get_unchecked_mut` ব্যবহার করে inner field project করা হয়েছে।
        let this = unsafe { self.get_unchecked_mut() };
        let inner = unsafe { Pin::new_unchecked(&mut this.future) };

        match inner.poll(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(val) => {
                let func = this.mapper.take().expect("MapFuture polled after Ready");
                Poll::Ready(func(val))
            }
        }
    }
}

fn block_on_simple<F: Future>(mut fut: F) -> F::Output {
    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VT)
    }
    fn noop(_: *const ()) {}
    static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VT)) };
    let mut cx = Context::from_waker(&waker);
    let mut pinned = unsafe { Pin::new_unchecked(&mut fut) };
    loop {
        if let Poll::Ready(res) = pinned.as_mut().poll(&mut cx) {
            return res;
        }
    }
}

fn main() {
    let countdown = CountdownFuture::new(3);
    let mapped = MapFuture {
        future: countdown,
        mapper: Some(|s: &str| format!("Rocket status => {}", s)),
    };

    let result = block_on_simple(mapped);
    println!("{}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_countdown_and_map_combinator() {
        let fut = MapFuture {
            future: CountdownFuture::new(2),
            mapper: Some(|msg: &str| msg.len()),
        };
        assert_eq!(block_on_simple(fut), "Liftoff!".len());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Why Pin<&mut Self> in Future::poll?" — Compile-time generated `async` state machine-এ
//    একটি local variable-এর reference অন্য একটি field-এ থাকতে পারে (self-referential struct)।
//    একে memory-তে move করলে সেই internal pointer dangling হয়ে যেত! `Pin` গ্যারান্টি দেয় যে
//    memory address আর বদলাবে না।
// 2. Pitfall: `Poll::Pending` রিটার্ন করার সময় `cx.waker()` save না করলে বা `wake()` কল না করলে
//    Executor আর কখনোই সেই Future-কে poll করবে না — Task চিরতরে হারিয়ে যাবে (Hung Future)!
