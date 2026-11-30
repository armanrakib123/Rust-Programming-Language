//! # Trait Methods - Method Receivers, Ambiguity Resolution (UFCS) ও Self Types
//!
//! ## কেন এটি FAANG ও Production Systems-এর জন্য গুরুত্বপূর্ণ?
//! একই স্ট্রাক্ট যখন একাধিক Trait ইমপ্লিমেন্ট করে, তখন দুটি ট্রেইটে একই নামের মেথড থাকতে পারে
//! (যেমন `Widget` এবং `Pilot` দুজনেরই `fly(&self)` আছে, বা `Clone` ও `MyClone` দুজনেরই `clone`)।
//! এছাড়া ট্রেইট মেথডে `self`, `&self`, `&mut self` এবং **Associated Functions** (যেগুলোতে `self` নেই)
//! কীভাবে কাজ করে এবং কীভাবে **UFCS (Universal Function Call Syntax)** দিয়ে অস্পষ্টতা দূর করা হয় তা জানা জরুরি।
//!
//! ## Core Concepts:
//! 1. **Method Receivers**:
//!    - `&self`: Read-only borrow
//!    - `&mut self`: Exclusive mutable borrow
//!    - `self`: Ownership move/consume (Builder pattern বা State transition-এ ব্যবহৃত)
//! 2. **Fully Qualified Syntax (UFCS)**: `<Type as Trait>::method(&instance)`।
//! 3. **Associated Functions without `self`**: `Trait::new()` কল করার জন্য `<Type as Trait>::new()`।

trait Pilot {
    fn fly(&self) -> &'static str;
    fn role_code() -> &'static str;
}

trait Wizard {
    fn fly(&self) -> &'static str;
    fn role_code() -> &'static str;
}

/// Ownership-consuming মেথড (`self`) ও মিউটেবল রিসিভার (`&mut self`) সহ ট্রেইট।
trait Transformable {
    fn boost(&mut self, factor: u32);
    fn finalize(self) -> String; // `self` নেওয়ায় অবজেক্টটি এখানেই কনজিউম হবে
}

struct Human {
    name: String,
    altitude: u32,
}

impl Human {
    /// টাইপের নিজস্ব (inherent) মেথড—ডট সিনট্যাক্স `human.fly()` দিলে এটিই অগ্রাধিকার পায়!
    fn fly(&self) -> &'static str {
        "হাত নাড়িয়ে হাঁটার চেষ্টা করছে (Inherent)"
    }
}

impl Pilot for Human {
    fn fly(&self) -> &'static str {
        "ক্যাপ্টেন হিসেবে বিমান উড়াচ্ছে (Pilot)"
    }

    fn role_code() -> &'static str {
        "PLT-01"
    }
}

impl Wizard for Human {
    fn fly(&self) -> &'static str {
        "জাদুর ঝাড়ুতে উড়ছে (Wizard)"
    }

    fn role_code() -> &'static str {
        "WIZ-99"
    }
}

impl Transformable for Human {
    fn boost(&mut self, factor: u32) {
        self.altitude += factor * 100;
    }

    fn finalize(self) -> String {
        format!("{} চূড়ান্ত উচ্চতায় পৌঁছেছে: {} মিটার", self.name, self.altitude)
    }
}

fn main() {
    println!("=== Trait Methods & UFCS Disambiguation ডেমো ===");

    let mut person = Human {
        name: String::from("আরিফ"),
        altitude: 500,
    };

    // ১. Inherent method বনাম Trait methods
    println!("ডট সিনট্যাক্স (Inherent): {}", person.fly());
    println!("Pilot ট্রেইট: {}", Pilot::fly(&person));
    println!("Wizard ট্রেইট: {}", Wizard::fly(&person));

    // ২. Associated Functions (যাদের `self` প্যারামিটার নেই) — এখানে Fully Qualified Syntax বাধ্যতামূলক!
    println!("Pilot Code: {}", <Human as Pilot>::role_code());
    println!("Wizard Code: {}", <Human as Wizard>::role_code());

    // ৩. &mut self এবং self (Ownership Move)
    person.boost(3);
    let summary = person.finalize(); // এর পর `person` আর ব্যবহার করা যাবে না!
    println!("{}", summary);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ufcs_disambiguation() {
        let h = Human {
            name: "Test".into(),
            altitude: 0,
        };
        assert!(h.fly().contains("Inherent"));
        assert!(Pilot::fly(&h).contains("Pilot"));
        assert!(Wizard::fly(&h).contains("Wizard"));
        assert_eq!(<Human as Pilot>::role_code(), "PLT-01");
        assert_eq!(<Human as Wizard>::role_code(), "WIZ-99");
    }

    #[test]
    fn test_self_receiver_moves_ownership() {
        let mut h = Human {
            name: "Hero".into(),
            altitude: 100,
        };
        h.boost(2);
        let msg = h.finalize();
        assert!(msg.contains("300 মিটার"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. Rust-এ Inherent Method সবসময় Trait Method-এর ওপর প্রাধান্য পায়। যেমন `Vec::len(&v)` লিখলে
//    `Vec`-এর নিজস্ব মেথড কল হয়।
// ২. `<Type as Trait>::associated_fn()` সিনট্যাক্সকে UFCS বলে—এটি তখনই আবশ্যক যখন `self` না থাকে
//    এবং কম্পাইলার বুঝতে পারে না কোন টাইপের ইমপ্লিমেন্টেশন কল করতে হবে।
// ৩. `self` (by value) গ্রহণ করা মেথড **Typestate Pattern**-এ ব্যবহৃত হয় (যেমন `Builder::build(self)`
//    বা `Connection<Open>::close(self)`) যাতে পুরোনো স্টেট দুর্ঘটনাবশত পুনরায় ব্যবহার না হয়!
