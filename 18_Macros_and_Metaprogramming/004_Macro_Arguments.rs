//! # 004: Macro Arguments (Fragment Specifiers: `expr`, `ident`, `ty`, `tt`, `stmt`, `pat`)
//!
//! ## Core Concepts:
//! - `ident`: identifier (variable/function নাম, যেমন `my_func`)
//! - `expr`: expression (যেমন `1 + 2`, `foo()`)
//! - `ty`: type (যেমন `u64`, `Vec<String>`)
//! - `tt`: single token tree (সবচেয়ে নমনীয় — nested forwarding-এর জন্য সেরা)

macro_rules! create_getter {
    ($fn_name:ident, $field:ident : $t:ty) => {
        pub fn $fn_name(&self) -> &$t {
            &self.$field
        }
    };
}

pub struct User {
    name: String,
    age: u32,
}

impl User {
    create_getter!(get_name, name: String);
    create_getter!(get_age, age: u32);
}

fn main() {
    let u = User {
        name: "Rafiq".into(),
        age: 26,
    };
    println!("User: {}, Age: {}", u.get_name(), u.get_age());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generated_getters() {
        let u = User { name: "A".into(), age: 30 };
        assert_eq!(u.get_name(), "A");
        assert_eq!(*u.get_age(), 30);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Follow-set rule: `expr` বা `stmt`-এর পর কেবল `,`, `;`, `=>` বসানো যায়; কিন্তু `tt` ও
//    `ident`-এর পর যেকোনো token বসানো যায়!
