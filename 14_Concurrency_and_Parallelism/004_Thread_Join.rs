//! # 004: Thread Join & Lifecycle Management (`JoinHandle::join`)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! একটি worker thread-এর কাজ শেষ না হওয়া পর্যন্ত main thread আগেভাগেই exit করলে
//! spawned thread মাঝপথে OS দ্বারা killed হয়ে যায় (data corruption বা incomplete I/O হতে পারে)।
//! `JoinHandle<T>`-এর মাধ্যমে parent thread নিরাপদে child thread-এর সমাপ্তির জন্য অপেক্ষা করে,
//! return value সংগ্রহ করে, এবং child thread panic করলে তা detect করে।
//!
//! ## Core Concepts:
//! - **`JoinHandle<T>`**: Spawned thread-এর একটি owned handle। এর `join()` method-টি calling thread-কে block করে।
//! - **`thread::Result<T>`**: `Result<T, Box<dyn Any + Send + 'static>>` — সফল হলে `Ok(T)`,
//!   আর child thread panic করলে `Err(panic_payload)` রিটার্ন করে।
//! - **Detached Thread**: `JoinHandle` drop করলে thread detach হয় (background-এ চলতে থাকে),
//!   কিন্তু `main()` return করলে পুরো process exit হয়!

use std::thread;
use std::time::Duration;

/// একাধিক worker thread চালিয়ে সবার ফলাফল নির্দিষ্ট ক্রমে (deterministic order) সংগ্রহ করে।
fn collect_worker_results(count: usize) -> Vec<(usize, u64)> {
    let mut handles = Vec::with_capacity(count);

    for id in 0..count {
        let handle = thread::spawn(move || {
            // ইচ্ছাকৃতভাবে উল্টো সময়ের sleep দিচ্ছি যাতে বোঝা যায় join order ফলাফলের order ঠিক রাখে
            let delay = ((count - id) * 10) as u64;
            thread::sleep(Duration::from_millis(delay));
            (id, (id as u64 + 1) * 100)
        });
        handles.push(handle);
    }

    // ভুল অভ্যাস: spawn loop-এর ভেতরেই `.join()` কল করলে কাজগুলো sequential হয়ে যাবে!
    // সঠিক অভ্যাস: সব thread আগে spawn করে পরে আলাদা loop-এ `.join()` কল করা।
    let mut results = Vec::with_capacity(count);
    for handle in handles {
        match handle.join() {
            Ok(val) => results.push(val),
            Err(_) => eprintln!("A worker thread panicked!"),
        }
    }
    results
}

/// `is_finished()` ব্যবহার করে non-blocking উপায়ে thread-এর অবস্থা চেক করার উদাহরণ।
fn poll_until_done(handle: thread::JoinHandle<&'static str>) -> &'static str {
    let mut checks = 0;
    // Note: Production-এ busy-loop করার বদলে `join()` বা Condvar/Channel ব্যবহার করা উচিত;
    // এখানে শুধু `is_finished()` API-এর ব্যবহার দেখানো হয়েছে।
    while !handle.is_finished() {
        checks += 1;
        thread::sleep(Duration::from_millis(5));
    }
    println!("Thread finished after {} status checks.", checks);
    handle.join().unwrap()
}

fn main() {
    let results = collect_worker_results(4);
    println!("Collected results in deterministic order: {:?}", results);

    let bg_job = thread::spawn(|| {
        thread::sleep(Duration::from_millis(20));
        "Background Indexing Complete"
    });
    let status = poll_until_done(bg_job);
    println!("Job status: {}", status);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_worker_results_order() {
        let res = collect_worker_results(3);
        assert_eq!(res, vec![(0, 100), (1, 200), (2, 300)]);
    }

    #[test]
    fn test_poll_until_done() {
        let h = thread::spawn(|| "done");
        assert_eq!(poll_until_done(h), "done");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Classic Pitfall: Loop-এর ভেতরে `thread::spawn(...).join()` লিখলে parallelism পুরোপুরি নষ্ট হয়ে
//    sequential execution-এ পরিণত হয়! সবসময় `Vec<JoinHandle>`-এ সংগ্রহ করে পরে join করতে হয়।
// 2. Resource Leak / Graceful Shutdown: Server shutdown-এর সময় background threads-কে join না করলে
//    in-flight requests বা database writes মাঝপথে কেটে যেতে পারে।
// 3. `join()` calling thread-কে block করে; যদি কোনো thread নিজের `JoinHandle`-এ নিজেই `join()` করে
//    (যদি কোনোভাবে সম্ভব হয়), তবে সাথে সাথে deadlock হয়।
