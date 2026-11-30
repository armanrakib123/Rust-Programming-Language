//! # 019: Parallel Processing & Data Parallelism (প্যারালাল প্রসেসিং ও ম্যাপ-রিডিউস)
//!
//! ## কেন এটি FAANG/Google এবং Production-এর জন্য গুরুত্বপূর্ণ?
//! Big Data analytics, Image/Video processing, Search ranking, এবং Cryptographic hashing-এর মতো
//! **CPU-bound** কাজে একটি বড় collection-কে সমান অংশে (chunks) ভাগ করে সব CPU core-এ একসাথে
//! চালানো গেলে latency কয়েকগুণ কমে যায়। `std::thread::scope` ব্যবহার করে কোনো external crate ছাড়াই
//! (zero-allocation chunks-সহ) **Map-Reduce** এবং **Data Parallelism** করা যায় (যা `rayon`-এর মূল ভিত্তি)।
//!
//! ## Core Concepts:
//! - **Data Parallelism**: একই অপারেশন ডেটার ভিন্ন ভিন্ন অংশের ওপর একসাথে চালানো।
//! - **Amdahl's Law**: প্রোগ্রামের যে অংশ sequential, তা মোট speedup-কে সীমাবদ্ধ করে।
//! - **Chunking**: প্রতিটি element-এর জন্য thread না বানিয়ে `N / num_cores` সাইজের chunk বানালে
//!   thread overhead নগণ্য হয়ে যায়।

use std::thread;

/// `thread::scope` দিয়ে `rayon`-এর `par_iter().map(...).reduce(...)`-এর মতো Parallel Map-Reduce।
fn parallel_map_reduce<T, R, M, Red>(
    data: &[T],
    num_threads: usize,
    identity: R,
    map_fn: M,
    reduce_fn: Red,
) -> R
where
    T: Sync,
    R: Send + Clone,
    M: Fn(&T) -> R + Sync,
    Red: Fn(R, R) -> R,
{
    if data.is_empty() {
        return identity;
    }

    let threads = num_threads.max(1).min(data.len());
    // প্রতি thread-এ সমানভাবে ভাগ করার জন্য ceiling division
    let chunk_size = (data.len() + threads - 1) / threads;

    let partial_results: Vec<R> = thread::scope(|s| {
        let mut handles = Vec::with_capacity(threads);

        for chunk in data.chunks(chunk_size) {
            let map_ref = &map_fn;
            let red_ref = &reduce_fn;
            let init = identity.clone();

            handles.push(s.spawn(move || {
                // প্রতিটি worker নিজের chunk-এ sequential map + local reduce করে
                // যাতে shared mutex ছাড়াই zero-contention হয়!
                let mut acc = init;
                for item in chunk {
                    acc = red_ref(acc, map_ref(item));
                }
                acc
            }));
        }

        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });

    // সব worker-এর আংশিক ফলাফল একত্রিত (Reduce) করা হচ্ছে
    partial_results
        .into_iter()
        .fold(identity, |acc, part| reduce_fn(acc, part))
}

/// CPU-bound কাজের উদাহরণ: নির্দিষ্ট রেঞ্জের মধ্যে Prime সংখ্যা গণনা।
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    let mut d = 3;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

fn main() {
    let numbers: Vec<u64> = (1..=50_000).collect();
    let cores = thread::available_parallelism().map(|n| n.get()).unwrap_or(2);

    let prime_count = parallel_map_reduce(
        &numbers,
        cores,
        0usize,
        |&n| if is_prime(n) { 1 } else { 0 },
        |a, b| a + b,
    );

    println!(
        "Primes between 1 and 50,000 (computed on {} threads): {}",
        cores, prime_count
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum_of_squares() {
        let data: Vec<i64> = (1..=100).collect();
        let par_res = parallel_map_reduce(&data, 4, 0i64, |&x| x * x, |a, b| a + b);
        let seq_res: i64 = data.iter().map(|&x| x * x).sum();
        assert_eq!(par_res, seq_res);
    }

    #[test]
    fn test_parallel_prime_count_matches_sequential() {
        let data: Vec<u64> = (1..=2000).collect();
        let par = parallel_map_reduce(&data, 4, 0usize, |&n| usize::from(is_prime(n)), |a, b| a + b);
        let seq = data.iter().filter(|&&n| is_prime(n)).count();
        assert_eq!(par, seq);
    }

    #[test]
    fn test_empty_slice() {
        let empty: [i32; 0] = [];
        assert_eq!(parallel_map_reduce(&empty, 4, 0, |&x| x, |a, b| a + b), 0);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Granularity Problem: যদি chunk খুব ছোট হয় (যেমন প্রতিটি সংখ্যার জন্য thread), তবে
//    thread/synchronization overhead আসল কাজের চেয়ে বেশি হবে। আবার chunk খুব বড় হলে load imbalance হয়।
// 2. Associativity Requirement: `reduce_fn` অবশ্যই associative হতে হবে (যেমন `+`, `*`, `min`, `max`),
//    নইলে parallel chunk-এর কারণে ফলাফল বদলে যাবে (যেমন subtraction `-` associative নয়!)।
// 3. `rayon` crate: Production Rust-এ `.par_iter()` ব্যবহার করে adaptive work-stealing পাওয়া যায়।
