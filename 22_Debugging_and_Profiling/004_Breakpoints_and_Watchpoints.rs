//! # 004: Breakpoints and Watchpoints (কন্ডিশনাল ব্রেকপয়েন্ট ও ডেটা ওয়াচপয়েন্ট)
//!
//! ## Debugger Commands:
//! ```bash
//! # Conditional Breakpoint (কেবল নির্দিষ্ট iteration/ID-তে থামবে — 10,000 লুপে দারুণ কার্যকর!):
//! (gdb) break process_item if item_id == 999
//! (lldb) br s -n process_item -c "item_id == 999"
//!
//! # Hardware Watchpoint (যখনই কোনো memory address-এ value পরিবর্তন হবে তখনই প্রোগ্রাম থামবে!):
//! (gdb) watch my_counter
//! (lldb) watchpoint set variable my_counter
//! ```

pub fn simulate_loop(target_id: usize) -> usize {
    let mut state = 0usize;
    for item_id in 0..1000 {
        state = state.wrapping_add(item_id);
        if item_id == target_id {
            // এখানে conditional breakpoint সেট করে `state` inspect করা যায়
            return state;
        }
    }
    state
}

fn main() {
    println!("State at 500: {}", simulate_loop(500));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simulate_loop() {
        assert_eq!(simulate_loop(3), 0 + 1 + 2 + 3);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Memory corruption বা unexpected state mutation ধরতে Watchpoint হলো দ্রুততম অস্ত্র;
//    CPU hardware debug registers ব্যবহার করায় watchpoint-এ প্রোগ্রাম slow হয় না (৪টি পর্যন্ত)।
