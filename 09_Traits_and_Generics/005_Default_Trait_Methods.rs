//! # Default Trait Methods - কোড পুনঃব্যবহার ও Template Method Pattern
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! স্ট্যান্ডার্ড লাইব্রেরির `Iterator` ট্রেইটে ৭০+ মেথড আছে (`map`, `filter`, `fold`, `collect` ইত্যাদি),
//! কিন্তু আপনাকে ইমপ্লিমেন্ট করতে হয় মাত্র **১টি মেথড (`next`)**! কারণ বাকি সবগুলো হলো **Default Trait Methods**
//! যা `next()`-এর ওপর ভিত্তি করে লেখা! এটি **Template Method Pattern**-এর সবচেয়ে পরিচ্ছন্ন Rust রূপ।
//!
//! ## Core Concepts:
//! 1. **Minimal Required Surface**: ইমপ্লিমেন্টরকে কেবল মূল ১-২টি মেথড লিখতে বাধ্য করা এবং
//!    বাকি হেল্পার মেথড ডিফল্ট হিসেবে দেওয়া।
//! 2. **Overriding Defaults**: পারফরম্যান্স অপ্টিমাইজেশনের জন্য (যেমন `Iterator::nth` বা `size_hint`)
//!    নির্দিষ্ট টাইপ চাইলে ডিফল্ট মেথড ওভাররাইড করতে পারে!
//! 3. **Calling Required Methods from Defaults**: ডিফল্ট মেথডের ভেতর থেকে ট্রেইটের অন্যান্য মেথড কল করা।

/// একটি ডেটা স্ট্রিম বা স্টোরেজের জন্য কাস্টম ট্রেইট (যেখানে ১টি required, ৩টি default মেথড আছে)
pub trait MetricsCollector {
    /// Required Method: প্রতিটি কালেক্টরকে এটি ইমপ্লিমেন্ট করতেই হবে
    fn record_raw(&mut self, metric_name: &str, value: f64);

    /// Required Method: নাম রিটার্ন করে
    fn collector_name(&self) -> &str;

    /// Default Method ১: কাউন্টার ১ বাড়ানো
    fn increment_counter(&mut self, metric_name: &str) {
        self.record_raw(metric_name, 1.0);
    }

    /// Default Method ২: ল্যাটেন্সি মিলিসেকেন্ডে রেকর্ড করা
    fn record_latency_ms(&mut self, endpoint: &str, ms: f64) {
        let key = format!("http.latency.{}", endpoint);
        self.record_raw(&key, ms);
    }

    /// Default Method ৩: ব্যাচ রেকর্ডিং (ইমপ্লিমেন্টর চাইলে দ্রুততর বাল্ক ইমপ্লিমেন্টেশন দিয়ে ওভাররাইড করতে পারে)
    fn record_batch(&mut self, items: &[(&str, f64)]) {
        for &(name, val) in items {
            self.record_raw(name, val);
        }
    }
}

/// সহজ ইমপ্লিমেন্টেশন: ডিফল্ট মেথডগুলো ব্যবহার করে
struct ConsoleMetrics {
    events: Vec<(String, f64)>,
}

impl ConsoleMetrics {
    fn new() -> Self {
        Self { events: Vec::new() }
    }
}

impl MetricsCollector for ConsoleMetrics {
    fn record_raw(&mut self, metric_name: &str, value: f64) {
        println!("[{}] {} = {}", self.collector_name(), metric_name, value);
        self.events.push((metric_name.to_string(), value));
    }

    fn collector_name(&self) -> &str {
        "Console"
    }
}

/// অপ্টিমাইজড ইমপ্লিমেন্টেশন: `record_batch` ডিফল্ট মেথডকে ওভাররাইড করে pre-allocate করে!
struct BufferedMetrics {
    buffer: Vec<(String, f64)>,
}

impl BufferedMetrics {
    fn new() -> Self {
        Self { buffer: Vec::new() }
    }
}

impl MetricsCollector for BufferedMetrics {
    fn record_raw(&mut self, metric_name: &str, value: f64) {
        self.buffer.push((metric_name.to_string(), value));
    }

    fn collector_name(&self) -> &str {
        "Buffered"
    }

    /// ডিফল্ট মেথড ওভাররাইড: একসাথে ভেক্টর রিজার্ভ করে অ্যালোকেশন কমানো
    fn record_batch(&mut self, items: &[(&str, f64)]) {
        self.buffer.reserve(items.len());
        for &(name, val) in items {
            self.buffer.push((name.to_string(), val));
        }
    }
}

fn run_workload<M: MetricsCollector>(metrics: &mut M) {
    metrics.increment_counter("requests.total");
    metrics.record_latency_ms("checkout", 14.5);
    metrics.record_batch(&[("db.reads", 3.0), ("cache.hits", 2.0)]);
}

fn main() {
    println!("=== Default Trait Methods ডেমো ===");

    let mut console = ConsoleMetrics::new();
    run_workload(&mut console);
    println!("Console মোট রেকর্ড: {}\n", console.events.len());

    let mut buffered = BufferedMetrics::new();
    run_workload(&mut buffered);
    println!("Buffered মোট রেকর্ড: {}", buffered.buffer.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_methods_work_out_of_the_box() {
        let mut c = ConsoleMetrics::new();
        c.increment_counter("hits");
        c.record_latency_ms("login", 12.0);
        assert_eq!(c.events.len(), 2);
        assert_eq!(c.events[0], ("hits".into(), 1.0));
        assert_eq!(c.events[1], ("http.latency.login".into(), 12.0));
    }

    #[test]
    fn test_overridden_batch_method() {
        let mut b = BufferedMetrics::new();
        b.record_batch(&[("a", 1.0), ("b", 2.0), ("c", 3.0)]);
        assert_eq!(b.buffer.len(), 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ ওভাররাইড করা ডিফল্ট মেথড থেকে `super.method()` কল করার কোনো সরাসরি সিনট্যাক্স নেই!
//    যদি ওভাররাইড করার পরও মূল লজিক দরকার হয়, তবে মূল লজিকটিকে একটি আলাদা প্রাইভেট বা হেল্পার ফাংশনে রাখুন।
// ২. **SemVer Compatibility**: একটি পাবলিক ট্রেইটে নতুন required মেথড যোগ করা হলো **Breaking Change**,
//    কিন্তু একটি নতুন **Default Method** (যদি নাম কনফ্লিক্ট না হয়) যোগ করা সাধারণত নন-ব্রেকিং হিসেবে ধরা হয়।
// ৩. `PartialEq` ট্রেইট কেবল `eq` required রাখে এবং `ne` ডিফল্ট হিসেবে (`!self.eq(other)`) দেয়।
