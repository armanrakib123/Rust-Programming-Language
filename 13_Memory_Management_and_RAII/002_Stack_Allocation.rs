//! # 002: Stack Allocation (স্ট্যাক মেমরি, Stack Frame ও Stack Overflow)
//!
//! Stack হলো LIFO (Last-In, First-Out) মেমরি অঞ্চল যা প্রতিটি thread-এর জন্য নির্ধারিত (সাধারণত OS-এ 1 MB - 8 MB)।
//! Stack allocation অত্যন্ত দ্রুত—কারণ নতুন ডেটা রাখতে CPU কেবল Stack Pointer (`RSP` / `SP`) রেজিস্টার
//! সরিয়ে দেয় (O(1), মাত্র ১-২টি CPU cycle, কোনো system call বা lock লাগে না)!
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - Stack-এ ডেটা রাখলে CPU L1/L2 Cache Locality সর্বোচ্চ হয়।
//! - কিন্তু বড় অ্যারে বা গভীর recursion করলে **Stack Overflow** হয় (প্রোডাকশনে পুরো প্রসেস abort হয়!)।
//!
//! ## Complexity:
//! - Stack Push/Pop: O(1) — আক্ষরিকভাবে একটি pointer যোগ/বিয়োগ।

use std::mem;

/// Stack-এ থাকা ফিক্সড-সাইজ struct (`Copy` ইমপ্লিমেন্ট করা হয়েছে)।
#[derive(Debug, Clone, Copy)]
struct Point3D {
    x: f64,
    y: f64,
    z: f64,
}

fn compute_distance_sq(a: Point3D, b: Point3D) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    dx * dx + dy * dy + dz * dz
}

/// প্রতিটি ফাংশন কল Stack-এ একটি নতুন Stack Frame তৈরি করে (নিচের দিকে ঠিকানা কমে সাধারণত x86_64-এ)।
fn stack_frame_depth_demo(depth: u32) {
    let local_marker: u64 = depth as u64;
    println!(
        "Depth {}: local_marker-এর Stack ঠিকানা = {:p}",
        depth, &local_marker
    );
    if depth > 0 {
        stack_frame_depth_demo(depth - 1);
    }
}

/// গভীর recursion-এ Stack Overflow এড়াতে Tail-recursion বা Iterative লুপ ব্যবহার করা উচিত।
fn iterative_sum(n: u64) -> u64 {
    // O(1) stack space—n = 10_000_000 হলেও Stack Overflow হবে না!
    let mut acc = 0_u64;
    for i in 1..=n {
        acc = acc.saturating_add(i);
    }
    acc
}

fn main() {
    let p1 = Point3D { x: 1.0, y: 2.0, z: 3.0 };
    let p2 = Point3D { x: 4.0, y: 6.0, z: 3.0 };
    println!(
        "Point3D সাইজ: {} bytes, দূরত্ব^2: {}",
        mem::size_of::<Point3D>(),
        compute_distance_sq(p1, p2)
    );

    // Stack frame বৃদ্ধির দিক পর্যবেক্ষণ
    stack_frame_depth_demo(3);

    // বড় ডেটা কখনোই সরাসরি Stack-এ রাখা ঠিক নয়; যেমন [0u8; 4_000_000] Stack Overflow ঘটাতে পারে!
    // ছোট স্ট্যাক অ্যারে নিরাপদ:
    let small_buf = [0_u8; 256];
    println!("Small stack buffer len: {}", small_buf.len());
    println!("Iterative sum(100): {}", iterative_sum(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_point_copy_semantics() {
        let p1 = Point3D { x: 0.0, y: 0.0, z: 0.0 };
        let p2 = p1; // Copy ঘটে, Move নয়!
        assert_eq!(compute_distance_sq(p1, p2), 0.0);
    }

    #[test]
    fn test_iterative_sum_constant_stack_space() {
        assert_eq!(iterative_sum(10), 55);
        assert_eq!(iterative_sum(100_000), 5_000_050_000);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ Tail Call Optimization (TCO) গ্যারান্টিড নয়! তাই খুব গভীর recursion-এ (যেমন ১ লক্ষ depth)
//    `--release` মোডেও Stack Overflow হতে পারে; সর্বদা iterative loop বা explicit `Vec` stack ব্যবহার করুন।
// ২. `Box::new([0u8; 10_000_000])` লিখলে Debug মোডে প্রথমে Stack-এ তৈরি হয়ে তারপর Heap-এ copy হতে গিয়ে
//    Stack Overflow হতে পারে! সমাধান: `vec![0u8; 10_000_000].into_boxed_slice()` সরাসরি Heap-এ তৈরি করে।
// ৩. Async state machine-এ বড় local array রাখলে পুরো Future-এর stack size বিশাল হয়ে যায়!
