//! # 015: Rust Analyzer Usage (রাস্ট-অ্যানালাইজার ব্যবহার ও টিপস)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! `rust-analyzer` হলো আধুনিক LSP (Language Server Protocol) ইঞ্জিন। এটি ইনক্রিমেন্টাল
//! কম্পাইলেশন, ম্যাক্রো এক্সপ্যানশন, এবং কোড অ্যাকশন (`Add missing match arms`,
//! `Fill struct fields`, `Inline function`) দিয়ে বড় কোডবেসে রিফ্যাক্টরিং নিরাপদ ও দ্রুত করে।
//!
//! ## Key Commands & Actions (VS Code Command Palette)
//! ```text
//! - `rust-analyzer: Expand macro recursively` -> `println!`, `#[derive(...)]` কী কোড তৈরি করছে দেখা
//! - `rust-analyzer: View Memory Layout`       -> Struct-এর size, alignment, padding বাইট দেখা
//! - `rust-analyzer: Run` / `Debug` Lens       -> সরাসরি `#[test]` বা `fn main()` এর ওপর ক্লিকযোগ্য বাটন
//! - `Code Action (Ctrl + .)`                  -> Exhaustive match arms জেনারেট করা বা trait impl করা
//! ```
//!
//! ## Large Repo Performance Tuning (`.vscode/settings.json`)
//! ```json
//! {
//!   "rust-analyzer.cargo.buildScripts.enable": true,
//!   "rust-analyzer.procMacro.enable": true,
//!   "rust-analyzer.check.extraArgs": ["--target-dir", "target/ra-check"]
//! }
//! ```

/// `rust-analyzer: View Memory Layout` যেভাবে struct-এর size ও alignment হিসাব করে, তার একটি ডেমো।
#[repr(C)]
#[derive(Debug)]
struct UnoptimizedPacket {
    flag: u8,       // 1 byte + 7 bytes padding!
    timestamp: u64, // 8 bytes
    kind: u8,       // 1 byte + 7 bytes trailing padding!
}

#[repr(C)]
#[derive(Debug)]
struct OptimizedPacket {
    timestamp: u64, // 8 bytes
    flag: u8,       // 1 byte
    kind: u8,       // 1 byte + 6 bytes trailing padding (অনেক কম মেমোরি!)
}

/// Rust-এর ডিফল্ট `#[repr(Rust)]` কম্পাইলারকে স্বয়ংক্রিয়ভাবে ফিল্ড রি-অর্ডার করতে দেয়।
#[derive(Debug)]
struct AutoReorderedPacket {
    flag: u8,
    timestamp: u64,
    kind: u8,
}

fn main() {
    use std::mem::{align_of, size_of};

    println!(
        "UnoptimizedPacket (repr(C)): size={}, align={}",
        size_of::<UnoptimizedPacket>(),
        align_of::<UnoptimizedPacket>()
    );
    println!(
        "OptimizedPacket   (repr(C)): size={}, align={}",
        size_of::<OptimizedPacket>(),
        align_of::<OptimizedPacket>()
    );
    println!(
        "AutoReordered     (Rust)   : size={}, align={}",
        size_of::<AutoReorderedPacket>(),
        align_of::<AutoReorderedPacket>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn test_memory_layout_optimization() {
        assert_eq!(size_of::<UnoptimizedPacket>(), 24);
        assert_eq!(size_of::<OptimizedPacket>(), 16);
        assert_eq!(size_of::<AutoReorderedPacket>(), 16);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Target Dir Lock Contention: আপনি যদি টার্মিনালে `cargo build` চালান আর একই সময়
//    `rust-analyzer` ব্যাকগ্রাউন্ডে `cargo check` চালায়, তবে উভয়ে `target/` ফাইল লক করে বসে থাকে।
//    তাই `rust-analyzer`-কে আলাদা `--target-dir target/ra-check` দিলে কোনো অপেক্ষা করতে হয় না!
// 2. Macro Expansion: জটিল `#[derive(Serialize)]` বা `tokio::main` এরর বুঝতে
//    `Expand macro recursively` ফিচারটি ব্যবহার করুন।
// 3. `#[repr(Rust)]`: ডিফল্টভাবে Rust struct ফিল্ডের অর্ডার বদলে মেমোরি প্যাডিং কমায় (C-তে এটা হয় না)।
