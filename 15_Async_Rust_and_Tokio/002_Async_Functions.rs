//! # 002: Async Functions & Desugaring (`async fn` ও Lifetime Rules)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! `async fn` দেখতে সাধারণ synchronous function-এর মতো হলেও, compile-time-এ এর return type
//! এবং lifetime semantics সম্পূর্ণ ভিন্ন! বিশেষ করে reference (`&str`) নেওয়া `async fn`,
//! `async move` block, এবং `'static` bound (`tokio::spawn`-এর জন্য প্রয়োজনীয়) নিয়ে প্রায় সব
//! সিনিয়র Rust ডেভেলপার শুরুতে compiler error-এ আটকে যান।
//!
//! ## Core Concepts:
//! - **Desugaring**: `async fn foo(x: &str) -> usize` মূলত সমতুল্য:
//!   `fn foo<'a>(x: &'a str) -> impl Future<Output = usize> + 'a` (এখানে `'a` capture হয়!)।
//! - **`async move` vs `async`**: `async move` environment-এর ownership ভেতরে নেয়, ফলে Future-টি `'static` হতে পারে।
//! - **Trait-এ Async**: Rust 1.75 থেকে `trait` এর ভেতর সরাসরি `async fn` সাপোর্ট করে (RPITIT),
//!   তবে `dyn Trait` বা `Send` bound চাইলে explicit `-> impl Future<...> + Send` বা `async_trait` লাগে।

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn simple_block_on<F: Future>(mut fut: F) -> F::Output {
    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VT)
    }
    fn noop(_: *const ()) {}
    static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VT)) };
    let mut cx = Context::from_waker(&waker);
    let mut pinned = unsafe { Pin::new_unchecked(&mut fut) };
    loop {
        if let Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
            return val;
        }
    }
}

/// ১. সাধারণ `async fn` যা input reference `&str` capture করে।
/// এর return Future-টি `input`-এর lifetime `'a`-এর সাথে বাঁধা।
async fn count_words(input: &str) -> usize {
    input.split_whitespace().count()
}

/// ২. Desugared version: `async fn` ব্যবহার না করে `fn -> impl Future<Output = usize> + 'static`।
/// সুবিধা: `prefix` নিয়ে হিসাব করার আগেই owned String move করা যায়, ফলে Future-টি `'static` হয়!
fn owned_word_counter(text: String) -> impl Future<Output = usize> + 'static {
    async move {
        // `text` এখন Future-এর ভেতরে owned, তাই এই Future-টি যেকোনো thread-এ spawn করা যাবে
        text.split_whitespace().count()
    }
}

/// ৩. Async-safe early initialization (Sync কাজ আগে করে, শুধু async অংশটুকু Future-এ রাখা)।
fn prepare_and_greet(name: &str) -> impl Future<Output = String> + 'static {
    // Synchronous অংশটুকু সাথে সাথে চলে এবং `owned_name` তৈরি করে
    let owned_name = name.trim().to_uppercase();
    // Returning Future-টি আর `&str` borrow করছে না, তাই এটি `'static`!
    async move { format!("Welcome, {}!", owned_name) }
}

fn main() {
    let text = String::from("Rust async functions desugar to state machines");
    let count1 = simple_block_on(count_words(&text));

    // এখানে `owned_word_counter` ও `prepare_and_greet` দুটোই `'static` Future রিটার্ন করে
    let fut_static = owned_word_counter(text);
    let count2 = simple_block_on(fut_static);

    let greeting = simple_block_on(prepare_and_greet("  alice  "));
    println!("Word counts: {} == {}, Greeting: {}", count1, count2, greeting);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_fn_and_desugared_static_future() {
        let s = "hello async world";
        assert_eq!(simple_block_on(count_words(s)), 3);
        assert_eq!(simple_block_on(owned_word_counter(s.to_string())), 3);
        assert_eq!(
            simple_block_on(prepare_and_greet("  bob ")),
            "Welcome, BOB!"
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Classic Lifetime Trap: আপনি যদি `async fn handle(req: &Request)` লেখেন এবং সেটিকে
//    `tokio::spawn` করতে চান, compiler error দেবে কারণ `tokio::spawn` `'static` দাবি করে।
//    আমাদের `prepare_and_greet` প্যাটার্ন (`fn(&str) -> impl Future + 'static`) দিয়ে সহজেই সমাধান করা যায়!
// 2. Recursive `async fn`: একটি `async fn` সরাসরি নিজেকে `.await` করতে পারে না (কারণ infinite-size
//    state machine তৈরি হবে)। সমাধান: `Box::pin(recursive_fn(...)).await` ব্যবহার করা।
