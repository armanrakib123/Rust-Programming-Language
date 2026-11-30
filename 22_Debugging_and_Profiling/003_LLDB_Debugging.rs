//! # 003: LLDB Debugging with `rust-lldb` (macOS/Windows/Linux ডিবাগিং)
//!
//! ## CLI Commands (`rust-lldb` ও VS Code `CodeLLDB`):
//! ```bash
//! rust-lldb target/debug/my_app
//! (lldb) b main                             # main-এ breakpoint
//! (lldb) r                                  # run
//! (lldb) frame variable                     # বর্তমান frame-এর সব local variable দেখা
//! (lldb) bt                                 # backtrace
//! (lldb) thread list                        # সব active OS thread দেখা
//! ```
//!
//! ## VS Code Integration:
//! - Windows/macOS/Linux-এ **CodeLLDB** (`vadimcn.vscode-lldb`) extension সবচেয়ে ভালো কাজ করে।

pub fn find_peak(nums: &[i32]) -> Option<i32> {
    nums.iter().copied().max()
}

fn main() {
    let readings = [12, 45, 78, 33, 91, 54];
    println!("Peak reading: {:?}", find_peak(&readings));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_peak() {
        assert_eq!(find_peak(&[3, 9, 2]), Some(9));
        assert_eq!(find_peak(&[]), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Windows MSVC toolchain (`x86_64-pc-windows-msvc`)-এ PDB debug symbols তৈরি হয়;
//    CodeLLDB এই PDB সরাসরি পড়তে পারে!
