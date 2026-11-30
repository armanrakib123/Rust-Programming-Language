//! # 018: Production Debugging (Live Diagnostics, Core Dumps, Continuous Profiling)
//!
//! ## FAANG Production Debugging Playbook:
//! 1. **Dynamic Log Levels**: সার্ভার রিস্টার্ট না করেই runtime-এ `tracing_subscriber::reload`
//!    দিয়ে `INFO` থেকে নির্দিষ্ট endpoint-এর জন্য `DEBUG`/`TRACE` অন করা!
//! 2. **Core Dumps & Symbols**: Release binary-র debug symbols আলাদা `.dwp`/`.debug` ফাইলে
//!    সংরক্ষণ (`split-debuginfo`) যাতে crash-এর পর offline symbolication করা যায়।
//! 3. **Continuous Profiling**: Google-wide profiler (pprof / Pyroscope / Parca) 1% CPU overhead-এ
//!    সারাক্ষণ production flamegraph সংগ্রহ করে।

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LogLevel {
    Error = 1,
    Info = 2,
    Debug = 3,
}

pub struct DynamicLogger {
    level: AtomicU8,
}

impl DynamicLogger {
    pub const fn new(initial: LogLevel) -> Self {
        Self { level: AtomicU8::new(initial as u8) }
    }
    pub fn set_level(&self, lvl: LogLevel) {
        self.level.store(lvl as u8, Ordering::Relaxed);
    }
    pub fn should_log(&self, lvl: LogLevel) -> bool {
        (lvl as u8) <= self.level.load(Ordering::Relaxed)
    }
}

static LOGGER: DynamicLogger = DynamicLogger::new(LogLevel::Info);

fn main() {
    println!("Before reload - Debug enabled? {}", LOGGER.should_log(LogLevel::Debug));
    LOGGER.set_level(LogLevel::Debug); // Runtime Admin Endpoint থেকে বদলানো হলো!
    println!("After reload  - Debug enabled? {}", LOGGER.should_log(LogLevel::Debug));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dynamic_log_level() {
        let l = DynamicLogger::new(LogLevel::Error);
        assert!(!l.should_log(LogLevel::Info));
        l.set_level(LogLevel::Info);
        assert!(l.should_log(LogLevel::Info));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Production-এ `strip = true` দিলে binary ছোট হয়, কিন্তু panic backtrace-এ ফাংশনের নাম
//    হারিয়ে যায়! তাই `strip = "debuginfo"` বা symbol server রাখাই Google/FAANG standard।
