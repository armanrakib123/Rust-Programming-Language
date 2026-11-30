//! # 002: GDB Debugging with `rust-gdb` (লিনাক্সে GDB ডিবাগিং)
//!
//! ## CLI Commands (`rust-gdb`):
//! ```bash
//! cargo build                               # target/debug/my_app তৈরি করে (DWARF debug info সহ)
//! rust-gdb target/debug/my_app              # Rust pretty-printers (Vec, String, Enum) সহ GDB চালু
//! (gdb) break my_app::process_batch         # Breakpoint সেট
//! (gdb) run --arg1 val1                     # প্রোগ্রাম চালানো
//! (gdb) next / step / finish                # Step over / Step into / Step out
//! (gdb) print my_vec                        # Rust variable inspect করা
//! (gdb) backtrace                           # Call stack দেখা
//! ```

#[derive(Debug)]
pub struct Batch {
    pub id: u32,
    pub items: Vec<i32>,
}

pub fn process_batch(batch: &Batch) -> i32 {
    let mut acc = 0;
    for &x in &batch.items {
        acc += x;
    }
    acc
}

fn main() {
    let b = Batch { id: 1, items: vec![10, 20, 30] };
    println!("Batch {} sum = {}", b.id, process_batch(&b));
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. সাধারণ `gdb`-র বদলে **`rust-gdb`** ব্যবহার করলে `String`, `Vec`, ও `HashMap` raw pointer না
//    দেখিয়ে সুন্দর human-readable ফরম্যাটে দেখায়!
