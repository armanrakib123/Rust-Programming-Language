//! # 017: Function Parameters (ফাংশন প্যারামিটার: Value, Borrow ও Mut Borrow)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! C++-এর pass-by-value / pass-by-reference বনাম Rust-এর প্যারামিটার পাসিংয়ে এক বিশাল পার্থক্য
//! আছে—**Ownership Transfer (Move)**! ফাংশন প্যারামিটারে কখন `T` (Move/Consume), কখন `&T`
//! (Immutable Borrow), এবং কখন `&mut T` (Exclusive Mutable Borrow) নেবেন, সেই সিদ্ধান্তই
//! আপনার প্রোগ্রামের পারফরম্যান্স ও ergonomic API নির্ধারণ করে।
//!
//! ## Decision Matrix
//! - `T`      : ফাংশনটি ডেটার মালিকানা চায় (যেমন বিল্ডার প্যাটার্ন, thread-এ পাঠানো, বা drop করা)।
//! - `&T`     : শুধু পড়া (read-only) প্রয়োজন—শূন্য কপি, একই সাথে একাধিক পাঠক অনুমোদিত।
//! - `&mut T` : ইন-প্লেস পরিবর্তন প্রয়োজন—একই সময়ে শুধু একজন লেখক অনুমোদিত (Aliasing XOR Mutability)।

#[derive(Debug, Clone)]
struct RequestPayload {
    user: String,
    bytes: usize,
}

/// 1. Pass by Immutable Borrow (`&T`): ডেটা না সরিয়েই (Zero-copy) রিড করে।
fn estimate_cost(payload: &RequestPayload) -> usize {
    payload.bytes * 2 + payload.user.len()
}

/// 2. Pass by Mutable Borrow (`&mut T`): ইন-প্লেস মডিফিকেশন।
fn normalize_user(payload: &mut RequestPayload) {
    payload.user = payload.user.trim().to_lowercase();
}

/// 3. Pass by Value (`T`): ফাংশন ownership গ্রহণ (consume) করে ও রূপান্তরিত আউটপুট দেয়।
/// কলারের কাছে পুরোনো `RequestPayload` আর ব্যবহারযোগ্য থাকবে না (Use-after-move অসম্ভব!)।
fn finalize_log(payload: RequestPayload) -> String {
    format!("COMMITTED user={} size={}", payload.user, payload.bytes)
}

/// 4. Parameter Pattern Matching: প্যারামিটারের ভেতরেই টাপল বা ভ্যালু ডিস্ট্রাকচারিং!
fn manhattan_distance((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> i32 {
    (x1 - x2).abs() + (y1 - y2).abs()
}

fn main() {
    let mut req = RequestPayload {
        user: String::from("  Alice_Dev  "),
        bytes: 512,
    };

    normalize_user(&mut req);
    println!("Estimated cost: {}", estimate_cost(&req));

    // Ownership এখানে `finalize_log`-এর ভেতর Move হয়ে গেল
    let log_entry = finalize_log(req);
    println!("{}", log_entry);
    // println!("{:?}", req); // Compile Error: borrow of moved value `req`!

    println!("Distance: {}", manhattan_distance((1, 2), (4, 6)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parameter_modes() {
        let mut p = RequestPayload {
            user: String::from("  Bob "),
            bytes: 10,
        };
        normalize_user(&mut p);
        assert_eq!(p.user, "bob");
        assert_eq!(estimate_cost(&p), 23);
        assert_eq!(finalize_log(p), "COMMITTED user=bob size=10");
    }

    #[test]
    fn test_manhattan_distance() {
        assert_eq!(manhattan_distance((0, 0), (-3, 4)), 7);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Copy Types vs Non-Copy Types: `i32`, `bool`, `f64`-এর মতো `Copy` টাইপ ভ্যালু হিসেবে পাস করলে
//    তা স্ট্যাকে কপি হয় (কলারের ভেরিয়েবল বৈধ থাকে)। কিন্তু `String`, `Vec` পাস করলে Ownership Move হয়।
// 2. No Default/Optional Params: Rust-এ Python/C++-এর মতো `fn foo(a: i32 = 5)` নেই।
//    তার বদলে `Option<T>`, `Default` trait, বা Builder Pattern ব্যবহার করা হয়।
// 3. `mut param: T` vs `param: &mut T`: `fn f(mut v: Vec<i32>)` মানে ownership নিয়ে ভেতরে
//    বদলানো (বাইরের ভেরিয়েবলে কোনো প্রভাব পড়ে না যদি কপি/মুভ হয়), আর `&mut` মানে কলারের ভ্যালু বদলানো।
