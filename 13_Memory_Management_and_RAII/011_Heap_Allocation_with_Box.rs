//! # 011: Heap Allocation with Box (`Box<T>` ও Heap মেমোরি ব্যবস্থাপনা)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - বড় struct (যেমন 64KB buffer) function থেকে move করলে stack-এ copy হয়; `Box<T>` দিলে শুধু
//!   8-byte pointer move হয়!
//! - Recursive data structures এবং Trait Objects (`Box<dyn Trait>`)-এর জন্য `Box` অপরিহার্য।

#[derive(Debug)]
pub struct LargeFrame {
    pub id: u64,
    pub payload: [u8; 4096],
}

impl LargeFrame {
    pub fn boxed(id: u64) -> Box<Self> {
        // Box::new দিয়ে Heap-এ allocate করি; move-এ মাত্র 8 bytes কপি হবে
        Box::new(Self {
            id,
            payload: [0u8; 4096],
        })
    }
}

fn main() {
    let f = LargeFrame::boxed(101);
    println!("Box ptr size: {} bytes, Struct size: {} bytes", std::mem::size_of_val(&f), std::mem::size_of::<LargeFrame>());
    // Box::into_raw ও Box::from_raw দিয়ে FFI-এর জন্য ownership transfer করা যায়
    let raw = Box::into_raw(f);
    unsafe {
        // SAFETY: `raw` কেবলই Box::into_raw থেকে নেওয়া বৈধ pointer, একবারই reclaim হচ্ছে।
        let reclaimed = Box::from_raw(raw);
        println!("Reclaimed frame id: {}", reclaimed.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_box_size_and_reclaim() {
        assert_eq!(std::mem::size_of::<Box<LargeFrame>>(), std::mem::size_of::<usize>());
        let b = LargeFrame::boxed(7);
        assert_eq!(b.id, 7);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `Box::new([0u8; 10_000_000])` debug build-এ প্রথমে stack-এ তৈরি হয়ে stack overflow করতে পারে!
//    বড় array-র জন্য `vec![0u8; 10_000_000].into_boxed_slice()` সরাসরি heap-এ allocate করে।
