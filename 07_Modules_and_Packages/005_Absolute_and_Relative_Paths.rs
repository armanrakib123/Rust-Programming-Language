//! # 005: Absolute and Relative Paths (`crate::` vs relative)
//!
//! এই ফাইলে Module Tree-তে item খুঁজে পাওয়ার দুইটি উপায়—**Absolute Path** (`crate::...`) এবং
//! **Relative Path** (`self::`, `super::`, বা child module নাম)—তুলনা করা হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - Refactoring করার সময় module-এর অবস্থান বদলালে Absolute path (`crate::...`) না Relative path—কোনটি
//!   সহজে ভাঙবে না, তা স্থাপত্য (Architecture) ডিজাইনে গুরুত্বপূর্ণ।
//!
//! ## Core Concepts:
//! - **Absolute Path**: `crate::` দিয়ে শুরু হয় (বর্তমান crate-এর root থেকে)।
//! - **Relative Path**: বর্তমান module থেকেই শুরু হয় (যেমন `front_of_house::hosting::add_to_waitlist`)।
//! - **Shadowing Warning**: যদি local module-এর নাম আর crate-এর কোনো dependency-র নাম এক হয়, তবে `crate::` বা `::dep` ব্যবহার করে ambiguity দূর করা যায়।

mod config {
    pub const DEFAULT_TIMEOUT_MS: u64 = 5000;
}

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist(guest: &str) -> String {
            format!("Added {} to waitlist", guest)
        }
    }

    pub fn seat_guest(guest: &str) -> String {
        // Relative path: বর্তমান module (`front_of_house`)-এর ভেতরের `hosting`
        hosting::add_to_waitlist(guest)
    }
}

pub fn process_order(guest: &str) -> (String, u64) {
    // ১. Absolute path (crate root থেকে)
    let msg1 = crate::front_of_house::hosting::add_to_waitlist(guest);

    // ২. Relative path (বর্তমান module `crate` থেকে)
    let _msg2 = front_of_house::seat_guest(guest);

    // ৩. Absolute path দিয়ে config পড়া
    let timeout = crate::config::DEFAULT_TIMEOUT_MS;
    (msg1, timeout)
}

fn main() {
    let (msg, timeout) = process_order("Nadia");
    println!("{} (timeout={}ms)", msg, timeout);

    // `self::` দিয়ে explicit relative path
    println!("Via self: {}", self::front_of_house::seat_guest("Karim"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paths_resolve_identically() {
        let abs = crate::front_of_house::hosting::add_to_waitlist("A");
        let rel = front_of_house::hosting::add_to_waitlist("A");
        assert_eq!(abs, rel);
    }

    #[test]
    fn test_process_order() {
        let (msg, timeout) = process_order("TestUser");
        assert_eq!(msg, "Added TestUser to waitlist");
        assert_eq!(timeout, 5000);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কখন Absolute (`crate::`) আর কখন Relative ব্যবহার করবেন?
//    - একই module family-র ভেতরে (`front_of_house` -> `hosting`) Relative path ভালো, যাতে পুরো
//      `front_of_house`-কে অন্য কোথাও সরালেও ভেতরের code না ভাঙে।
//    - আলাদা domain module (যেমন `crate::config` বা `crate::error`) ব্যবহার করতে `crate::` Absolute path ভালো।
// 2. `self::` সাধারণত তখনই দরকার হয় যখন আপনার scope-এ একই নামের local variable বা re-export থাকে।
