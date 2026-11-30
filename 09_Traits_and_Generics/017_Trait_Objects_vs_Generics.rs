//! # 017: Trait Objects vs Generics (ট্রেইট অবজেক্ট বনাম জেনেরিকস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - সিস্টেম ডিজাইন ও API ডিজাইনে কখন `impl Trait` / `<T: Trait>` (Static) আর কখন
//!   `dyn Trait` (Dynamic) নেবেন, তার ওপর throughput, binary size ও flexibility নির্ভর করে।
//!
//! ## Comparison Table:
//! - **Generics (`<T: Trait>`)**: Zero runtime cost, inlining সম্ভব, homogeneous collection, বড় binary।
//! - **Trait Objects (`dyn Trait`)**: 1 vtable pointer indirection, heterogeneous collection, ছোট binary,
//!   object-safety constraint প্রযোজ্য।

pub trait Compression {
    fn name(&self) -> &'static str;
    fn compress_len(&self, input_len: usize) -> usize;
}

pub struct Lz4;
impl Compression for Lz4 {
    fn name(&self) -> &'static str { "LZ4" }
    fn compress_len(&self, input_len: usize) -> usize { input_len / 2 }
}

pub struct Zstd;
impl Compression for Zstd {
    fn name(&self) -> &'static str { "Zstd" }
    fn compress_len(&self, input_len: usize) -> usize { input_len / 3 }
}

/// 1. Generic Approach (Static Dispatch) — সর্বোচ্চ স্পিডের জন্য
pub fn benchmark_static<C: Compression>(algo: &C, payload_bytes: usize) -> ( &'static str, usize ) {
    (algo.name(), algo.compress_len(payload_bytes))
}

/// 2. Trait Object Approach (Dynamic Dispatch) — runtime-এ একাধিক algorithm একই list-এ রাখার জন্য
pub fn benchmark_dynamic(algos: &[&dyn Compression], payload_bytes: usize) -> Vec<(&'static str, usize)> {
    algos.iter().map(|a| (a.name(), a.compress_len(payload_bytes))).collect()
}

fn main() {
    let lz4 = Lz4;
    let zstd = Zstd;

    println!("Static LZ4: {:?}", benchmark_static(&lz4, 3000));

    let pipeline: Vec<&dyn Compression> = vec![&lz4, &zstd];
    println!("Dynamic Pipeline: {:?}", benchmark_dynamic(&pipeline, 3000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_static_vs_dynamic() {
        let lz4 = Lz4;
        let zstd = Zstd;
        assert_eq!(benchmark_static(&lz4, 600), ("LZ4", 300));
        let results = benchmark_dynamic(&[&lz4, &zstd], 600);
        assert_eq!(results, vec![("LZ4", 300), ("Zstd", 200)]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Return type: একটি ফাংশন যদি `if cond { A } else { B }` দুই ভিন্ন concrete টাইপ রিটার্ন করে,
//    তবে `-> impl Trait` compile হবে না! তখন `-> Box<dyn Trait>` ব্যবহার করতে হবে।
// 2. Default হিসেবে `Generics` ব্যবহার করুন; কেবল heterogeneous collection বা runtime plugin
//    দরকার হলেই `dyn Trait` নিন।
