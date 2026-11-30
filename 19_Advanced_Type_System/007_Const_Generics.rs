//! # 007: Const Generics (টাইপ সিস্টেমে কম্পাইল-টাইম মান)
//!
//! ## Core Concepts:
//! - `const N: usize` ব্যবহার করে type-level-এ fixed buffer size, ring buffer capacity, বা
//!   protocol frame length enforce করা যায়।

/// Heap allocation ছাড়াই Stack-allocated Fixed-Capacity Ring Buffer!
#[derive(Debug)]
pub struct StackRingBuffer<T, const CAP: usize> {
    buf: [Option<T>; CAP],
    head: usize,
    tail: usize,
    len: usize,
}

impl<T: Copy, const CAP: usize> StackRingBuffer<T, CAP> {
    pub fn new() -> Self {
        assert!(CAP > 0, "Capacity must be positive");
        Self {
            buf: [None; CAP],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, val: T) -> Result<(), T> {
        if self.len == CAP {
            return Err(val);
        }
        self.buf[self.tail] = Some(val);
        self.tail = (self.tail + 1) % CAP;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let val = self.buf[self.head].take();
        self.head = (self.head + 1) % CAP;
        self.len -= 1;
        val
    }
}

fn main() {
    let mut rb: StackRingBuffer<i32, 3> = StackRingBuffer::new();
    rb.push(10).unwrap();
    rb.push(20).unwrap();
    rb.push(30).unwrap();
    println!("Overflow push: {:?}", rb.push(40));
    println!("Popped: {:?}, {:?}", rb.pop(), rb.pop());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_const_generic_ring_buffer() {
        let mut rb: StackRingBuffer<u8, 2> = StackRingBuffer::new();
        assert!(rb.push(1).is_ok());
        assert!(rb.push(2).is_ok());
        assert_eq!(rb.push(3), Err(3));
        assert_eq!(rb.pop(), Some(1));
        assert!(rb.push(3).is_ok());
        assert_eq!(rb.pop(), Some(2));
        assert_eq!(rb.pop(), Some(3));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Embedded/Real-time সিস্টেমে `heapless::Vec<T, N>` ও `StackRingBuffer<T, N>` একই
//    const generic প্যাটার্ন ব্যবহার করে zero-heap guarantee দেয়।
