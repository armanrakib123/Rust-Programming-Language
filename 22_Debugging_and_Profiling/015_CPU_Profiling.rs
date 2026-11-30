//! # 015: CPU Profiling (CPU Hotspot, Inlining ও Vectorization বিশ্লেষণ)
//!
//! ## CLI Tools:
//! - `cargo asm` / `cargo-show-asm`: একটি Rust ফাংশনের generated x86/ARM assembly ও LLVM IR দেখায়!
//! - `samply record ./target/release/app`: macOS/Linux-এ Firefox Profiler UI-তে CPU sampling!

/// Compiler auto-vectorization (SIMD) সহজে বুঝতে পারে এমন contiguous slice sum:
#[inline(never)]
pub fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

fn main() {
    let a = vec![1.5f32; 1024];
    let b = vec![2.0f32; 1024];
    let t = std::time::Instant::now();
    let dp = std::hint::black_box(dot_product(&a, &b));
    println!("Dot product = {} in {:?}", dp, t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dot_product() {
        assert!((dot_product(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]) - 32.0).abs() < 1e-6);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `assert_eq!(a.len(), b.len())` লুপের আগে দিলে LLVM বুঝতে পারে bounds কখনো exceed হবে না,
//    ফলে লুপের ভেতরের সব **bounds checks এলিমিনেট** হয়ে auto-SIMD (AVX2/NEON) চালু হয়!
