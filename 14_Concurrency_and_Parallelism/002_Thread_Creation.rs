//! # 002: Thread Creation & Builder Configuration (থ্রেড তৈরি ও কনফিগারেশন)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Production সার্ভিসে thread-এর নামকরণ (debugging ও profiling-এর জন্য, যেমন `perf` বা `htop`)
//! এবং stack size নির্ধারণ (stack overflow প্রতিরোধ বা memory বাঁচাতে) অত্যন্ত জরুরি।
//! `std::thread::Builder` আমাদের low-level thread attributes নিয়ন্ত্রণ করার সুযোগ দেয়।
//!
//! ## Core Concepts:
//! - **1:1 Threading Model**: Rust-এর `std::thread` সরাসরি OS-এর native thread (POSIX `pthreads` বা Windows threads) ব্যবহার করে।
//! - **`thread::Builder`**: Custom thread name, custom stack size, এবং `io::Result<JoinHandle<T>>` রিটার্ন করে
//!   যাতে thread creation fail হলে program crash না করে gracefully error handle করা যায়।
//!
//! ## Complexity:
//! - Thread creation OS kernel syscall-এর ওপর নির্ভরশীল: `O(1)` amortized, তবে memory allocation (~stack size) লাগে।

use std::io;
use std::thread;

/// Custom নাম ও stack size দিয়ে একটি named worker thread তৈরি করে।
/// `thread::spawn`-এর বিপরীতে `Builder::spawn` Result রিটার্ন করে।
fn spawn_named_worker(name: &str, stack_bytes: usize, input: i32) -> io::Result<thread::JoinHandle<i32>> {
    thread::Builder::new()
        // Debugging ও thread dump পড়ার সময় এই নামটি দেখা যায়
        .name(name.to_string())
        // Custom stack size সেট করা (যেমন recursive algorithm-এ বড় stack, বা অনেক thread-এ ছোট stack)
        .stack_size(stack_bytes)
        .spawn(move || {
            // `thread::current()` বর্তমান running thread-এর handle দেয়
            let current = thread::current();
            let thread_name = current.name().unwrap_or("unnamed");
            println!(
                "[Thread: {} | ID: {:?}] Processing input {}",
                thread_name,
                current.id(),
                input
            );
            input * input
        })
}

/// প্রোগ্রামের জন্য available CPU parallelism (logical cores) সংখ্যা নির্ণয় করে।
fn get_hardware_concurrency() -> usize {
    thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

fn main() -> io::Result<()> {
    let cores = get_hardware_concurrency();
    println!("Available hardware parallelism (cores): {}", cores);

    // ১. সাধারণ `thread::spawn` ব্যবহার করে সহজ thread তৈরি
    let simple_handle = thread::spawn(|| {
        println!("Hello from default spawned thread!");
        42
    });

    // ২. `thread::Builder` ব্যবহার করে custom name ও 512 KB stack দিয়ে thread তৈরি
    let custom_handle = spawn_named_worker("billing-worker-1", 512 * 1024, 12)?;

    let simple_val = simple_handle.join().expect("Simple thread failed");
    let custom_val = custom_handle.join().expect("Custom thread failed");

    println!("Results -> simple: {}, custom: {}", simple_val, custom_val);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_named_worker_returns_square() {
        let handle = spawn_named_worker("test-worker", 256 * 1024, 9)
            .expect("Failed to spawn named worker");
        assert_eq!(handle.join().unwrap(), 81);
    }

    #[test]
    fn test_hardware_concurrency_is_at_least_one() {
        assert!(get_hardware_concurrency() >= 1);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `thread::spawn` vs `thread::Builder::spawn`: `thread::spawn` internally `Builder::new().spawn(...)`
//    কল করে এবং OS থেকে thread তৈরি করতে না পারলে panic করে! Production systems-এ OOM বা ulimit
//    পরিস্থিতিতে crash এড়াতে `Builder` দিয়ে error handle করা উত্তম।
// 2. Thread Naming: Google-এর মতো বড় সিস্টেমে হাজার হাজার thread চলে; প্রতিটি thread-pool-এর thread-কে
//    অর্থপূর্ণ নাম না দিলে CPU profiling বা deadlock debugging করা প্রায় অসম্ভব হয়ে পড়ে।
// 3. Pitfall: Stack size খুব ছোট (যেমন 4 KB) দিলে গভীর recursion বা বড় local array-তে Stack Overflow ঘটতে পারে।
