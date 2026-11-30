//! # Unsafe Traits (আনসেফ ট্রেইট ইমপ্লিমেন্টেশন)
//! 
//! এই মডিউলে আমরা দেখব কীভাবে `unsafe trait` তৈরি করতে হয় এবং কেন এগুলো প্রয়োজন।
//! 
//! ## Core Concepts:
//! - যে ট্রেইটের ইনভ্যারিয়েন্টগুলো কম্পাইলার অটোমেটিক চেক করতে পারে না, সেগুলোকে `unsafe trait` বলা হয়।
//! - যেমন: `Send` এবং `Sync` স্ট্যান্ডার্ড লাইব্রেরির আনসেফ ট্রেইট।

/// একটি কাস্টম আনসেফ ট্রেইট যা গ্যারান্টি দেয় টাইপটি হার্ডওয়্যার মেমোরি ম্যাপড।
unsafe trait HardwareAccessible {
    fn memory_address(&self) -> usize;
}

struct DeviceRegister {
    addr: usize,
}

// SAFETY: DeviceRegister সরাসরি হার্ডওয়্যার অ্যাড্রেস রিপ্রেজেন্ট করে এবং ইমপ্লিমেন্টার নিশ্চিত করেছে অ্যাড্রেস সঠিক।
unsafe impl HardwareAccessible for DeviceRegister {
    fn memory_address(&self) -> usize {
        self.addr
    }
}

fn main() {
    println!("=== Unsafe Traits Demo ===");
    let reg = DeviceRegister { addr: 0x8000_0000 };
    println!("Device Register Address: 0x{:X}", reg.memory_address());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unsafe_trait() {
        let reg = DeviceRegister { addr: 0x1000 };
        assert_eq!(reg.memory_address(), 0x1000);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Pitfall: `unsafe impl` লেখার সময় ট্রেইটের কন্ট্রাক্ট বা ইনভ্যারিয়েন্ট ব্রেক করা।
// 2. Interview Q: "What makes a trait unsafe?"
//    Ans: যখন ট্রেইটের মেথডগুলোর সঠিক কার্যকারিতা বা মেমোরি সেফটি ডিপেন্ড করে এমন কিছু ইনভ্যারিয়েন্টের ওপর যা কম্পাইলার এনফোর্স করতে পারে না।
