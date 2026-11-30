//! # 014: Enum Methods & State Transitions (ইনাম মেথড ও স্টেট ট্রানজিশন)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! ঠিক `struct`-এর মতোই `enum`-এর ওপরও `impl` ব্লক লিখে methods এবং associated functions
//! দেওয়া যায়। এতে ডেটা এবং তার আচরণ (behavior) একসাথে থাকে—এবং `match`-এর মাধ্যমে প্রতিটি
//! অবস্থার বৈধ transition নিশ্চিত করা যায়।
//!
//! ## Core Concepts:
//! - `impl MyEnum`: Read-only queries (`&self`), state mutations (`&mut self`), এবং consuming
//!   transitions (`self -> Self`) সবই সম্ভব।
//! - **In-place State Machine Update**: `fn advance(&mut self)`-এ `*self = ...` অথবা
//!   `std::mem::replace` ব্যবহার করে state বদলানো যায়।

#[derive(Debug, Clone, PartialEq, Eq)]
enum CircuitBreaker {
    Closed { failure_count: u32 },
    Open { opened_at_tick: u64 },
    HalfOpen { probe_successes: u32 },
}

impl CircuitBreaker {
    const FAILURE_THRESHOLD: u32 = 3;
    const COOLDOWN_TICKS: u64 = 10;
    const REQUIRED_PROBES: u32 = 2;

    fn new() -> Self {
        CircuitBreaker::Closed { failure_count: 0 }
    }

    fn allows_request(&self, current_tick: u64) -> bool {
        match self {
            CircuitBreaker::Closed { .. } | CircuitBreaker::HalfOpen { .. } => true,
            CircuitBreaker::Open { opened_at_tick } => {
                current_tick >= opened_at_tick + Self::COOLDOWN_TICKS
            }
        }
    }

    /// `&mut self`: ইভেন্ট অনুযায়ী state পরিবর্তন করে।
    fn record_failure(&mut self, current_tick: u64) {
        *self = match self {
            CircuitBreaker::Closed { failure_count } => {
                let next = *failure_count + 1;
                if next >= Self::FAILURE_THRESHOLD {
                    CircuitBreaker::Open {
                        opened_at_tick: current_tick,
                    }
                } else {
                    CircuitBreaker::Closed {
                        failure_count: next,
                    }
                }
            }
            CircuitBreaker::HalfOpen { .. } | CircuitBreaker::Open { .. } => {
                CircuitBreaker::Open {
                    opened_at_tick: current_tick,
                }
            }
        };
    }

    fn record_success(&mut self, current_tick: u64) {
        *self = match self {
            CircuitBreaker::Closed { .. } => CircuitBreaker::Closed { failure_count: 0 },
            CircuitBreaker::Open { opened_at_tick } => {
                if current_tick >= *opened_at_tick + Self::COOLDOWN_TICKS {
                    CircuitBreaker::HalfOpen { probe_successes: 1 }
                } else {
                    CircuitBreaker::Open {
                        opened_at_tick: *opened_at_tick,
                    }
                }
            }
            CircuitBreaker::HalfOpen { probe_successes } => {
                let next = *probe_successes + 1;
                if next >= Self::REQUIRED_PROBES {
                    CircuitBreaker::Closed { failure_count: 0 }
                } else {
                    CircuitBreaker::HalfOpen {
                        probe_successes: next,
                    }
                }
            }
        };
    }
}

fn main() {
    println!("=== 014: Enum Methods (Circuit Breaker) ===");
    let mut cb = CircuitBreaker::new();

    for t in 1..=3 {
        cb.record_failure(t);
        println!("Tick {}: {:?}", t, cb);
    }
    println!("Allowed at tick 5? {}", cb.allows_request(5));
    println!("Allowed at tick 15? {}", cb.allows_request(15));

    cb.record_success(15); // Open -> HalfOpen(1)
    cb.record_success(16); // HalfOpen(1) -> Closed
    println!("Recovered state at tick 16: {:?}", cb);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circuit_breaker_transitions() {
        let mut cb = CircuitBreaker::new();
        cb.record_failure(1);
        cb.record_failure(2);
        assert!(matches!(cb, CircuitBreaker::Closed { failure_count: 2 }));
        cb.record_failure(3);
        assert_eq!(cb, CircuitBreaker::Open { opened_at_tick: 3 });
        assert!(!cb.allows_request(10));
        assert!(cb.allows_request(13));
        cb.record_success(13);
        cb.record_success(14);
        assert_eq!(cb, CircuitBreaker::Closed { failure_count: 0 });
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Distributed Systems (Google/Netflix)-এ **Circuit Breaker** অত্যন্ত পরিচিত একটি ডিজাইন প্যাটার্ন,
//    আর Rust-এর `enum` দিয়ে এটি মডেল করলে প্রতিটি state-এর প্রয়োজনীয় ডেটা কেবল সেই state-এর ভেতরেই
//    সুরক্ষিত থাকে।
// 2. যদি enum variant-এর ভেতর non-`Copy` ডেটা (`String`, `Vec`) থাকে এবং `&mut self` থেকে সেটির
//    মালিকানা নিয়ে নতুন state বানাতে হয়, তবে `std::mem::replace(self, ...)` বা `std::mem::take` লাগে।
