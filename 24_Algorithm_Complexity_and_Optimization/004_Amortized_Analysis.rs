//! # 004: Amortized Analysis (`Vec::push` ও `MinStack` / Two-Stack Queue)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - `Vec::push()` মাঝে মাঝে capacity দ্বিগুণ করে $O(n)$ সময় নিলেও, পরপর $n$ বার `push` করলে
//!   মোট খরচ হয় $\sim 2n$ -> অর্থাৎ প্রতি `push`-এর **Amortized Time = $O(1)$**!
//! - Two-Stack Queue-তেও `dequeue` মাঝে মাঝে $O(n)$ transfer করে, কিন্তু প্রতিটি উপাদান জীবনে
//!   সর্বোচ্চ একবারই transfer হয় -> **Amortized $O(1)$**!

/// Two-Stack Queue: Amortized $O(1)$ push ও pop!
#[derive(Default)]
pub struct TwoStackQueue<T> {
    in_stack: Vec<T>,
    out_stack: Vec<T>,
}

impl<T> TwoStackQueue<T> {
    pub fn push(&mut self, val: T) {
        self.in_stack.push(val);
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.out_stack.is_empty() {
            while let Some(v) = self.in_stack.pop() {
                self.out_stack.push(v);
            }
        }
        self.out_stack.pop()
    }
}

fn main() {
    let mut v = Vec::new();
    for i in 0..16 {
        let old_cap = v.capacity();
        v.push(i);
        if v.capacity() != old_cap {
            println!("Vec grew at len {}: capacity {} -> {}", i + 1, old_cap, v.capacity());
        }
    }

    let mut q = TwoStackQueue::default();
    q.push(1);
    q.push(2);
    println!("Queue pop: {:?}, {:?}", q.pop(), q.pop());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_stack_queue() {
        let mut q = TwoStackQueue::default();
        q.push(10);
        q.push(20);
        assert_eq!(q.pop(), Some(10));
        q.push(30);
        assert_eq!(q.pop(), Some(20));
        assert_eq!(q.pop(), Some(30));
        assert_eq!(q.pop(), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Real-time / Hard Latency SLA (যেমন HFT বা audio engine)-তে **Amortized $O(1)$** যথেষ্ট
//    নয়, কারণ একক একটি $O(n)$ resize spike p999 latency নষ্ট করে; সেখানে `with_capacity` লাগে!
