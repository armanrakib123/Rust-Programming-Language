//! # 016: Async vs Threaded Concurrency (অ্যাসিঙ্ক বনাম থ্রেডেড কনকারেন্সি)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Google/FAANG System Design ও Rust ইন্টারভিউয়ে প্রায়ই আসে: "কখন OS Threads আর কখন Async ব্যবহার করবেন?"
//!
//! ## Architectural Trade-offs:
//! - **OS Threads (`std::thread` / Rayon)**:
//!   - প্রতিটি thread ~2MB–8MB stack নেয়; context switch kernel-এ হয় (~microseconds)।
//!   - **সেরা ক্ষেত্র**: CPU-bound কাজ (encryption, compression, ML inference, video encoding)।
//! - **Async Tasks (`tokio` / `async-std`)**:
//!   - প্রতিটি task মাত্র কয়েক শত bytes heap memory নেয় (M:N user-space scheduling); 100,000+ concurrent connections সম্ভব!
//!   - **সেরা ক্ষেত্র**: I/O-bound কাজ (HTTP servers, DB queries, WebSockets, proxies)।

use std::time::Instant;

/// CPU-bound কাজ বনাম I/O wait-এর আচরণগত তুলনা মডেল।
#[derive(Debug, PartialEq)]
pub enum WorkloadType {
    CpuBound,
    HighConcurrencyIoBound,
    MixedCpuAndIo,
}

pub fn recommend_model(workload: WorkloadType) -> &'static str {
    match workload {
        WorkloadType::CpuBound => "OS Thread Pool / Rayon (No async overhead, utilizes all CPU cores)",
        WorkloadType::HighConcurrencyIoBound => "Async Runtime / Tokio (Handles 100k+ idle sockets with minimal RAM)",
        WorkloadType::MixedCpuAndIo => "Tokio for I/O + spawn_blocking / Rayon bridge for CPU tasks",
    }
}

fn main() {
    let start = Instant::now();
    for w in [
        WorkloadType::CpuBound,
        WorkloadType::HighConcurrencyIoBound,
        WorkloadType::MixedCpuAndIo,
    ] {
        println!("{:?} => {}", w, recommend_model(w));
    }
    println!("Evaluated in {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concurrency_model_recommendation() {
        assert!(recommend_model(WorkloadType::CpuBound).contains("Rayon"));
        assert!(recommend_model(WorkloadType::HighConcurrencyIoBound).contains("Tokio"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Async is not faster for a single request!" — Async throughput (অনেক concurrent request) বাড়ায়,
//    কিন্তু একটি single CPU task-কে দ্রুত করে না।
// 2. Blocking an async executor: Async ফাংশনের ভেতর `std::thread::sleep` বা ভারী `std::sync::Mutex`
//    ধরে রাখলে ওই OS thread-এ থাকা হাজারো অন্য task আটকে যায় (Starvation)!
