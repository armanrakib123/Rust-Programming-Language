//! # 002: Never Type (`!` — Uninhabited Type)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - `!` (Never type) এমন একটি টাইপ যার কোনো value থাকতে পারে না (এটি কেবল তখনই আসে যখন
//!   কোনো expression কখনোই return করে না, যেমন `return`, `break`, `continue`, `panic!()`, `loop {}`)।
//! - `!` যেকোনো টাইপ `T`-তে coerce হতে পারে, তাই `match`-এর সব arm-এর টাইপ মেলে!

fn parse_port(s: &str) -> u16 {
    match s.parse::<u16>() {
        Ok(p) => p,
        Err(_) => panic!("Invalid port"), // `panic!`-এর টাইপ `!`, যা `u16`-তে coerce হয়!
    }
}

/// `loop` থেকে `break` ছাড়া বের হওয়া না গেলে তার টাইপ `!`
fn _infinite_worker() -> ! {
    loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

fn main() {
    let port = parse_port("8080");
    println!("Parsed port: {}", port);

    // `Result<T, Infallible>` — std::convert::Infallible একটি uninhabited enum (`enum Infallible {}`),
    // অর্থাৎ Err branch কখনোই ঘটতে পারবে না!
    let ok: Result<i32, std::convert::Infallible> = Ok(42);
    let Ok(val) = ok; // Compiler জানে Err impossible, তাই unwrap ছাড়াই destructure বৈধ!
    println!("Infallible unwrap: {}", val);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_never_coercion() {
        assert_eq!(parse_port("443"), 443);
        let nums = [1, 2, 3];
        let mut found = 0;
        for &n in &nums {
            let x: i32 = if n == 2 { n } else { continue }; // `continue` -> `!` -> `i32`
            found = x;
        }
        assert_eq!(found, 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Type Theory-তে `!` হলো **Bottom Type** (Empty set $\bot$), আর `()` হলো **Unit Type** (1 value)।
