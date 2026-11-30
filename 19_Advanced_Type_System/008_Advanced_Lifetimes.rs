//! # 008: Advanced Lifetimes (Outlives `'a: 'b`, Variance, এবং `T: 'a`)
//!
//! ## Core Concepts:
//! - `'a: 'b` মানে lifetime `'a` অন্তত `'b`-এর সমান বা বেশি সময় বেঁচে থাকবে (`'a outlives 'b`)।
//! - `T: 'a` মানে টাইপ `T`-এর ভেতরে থাকা সব reference অন্তত `'a` পর্যন্ত valid থাকবে (owned type হলে `'static`ও `'a` মেনে চলে)।
//! - **Variance**: `&'a T` হলো `'a` এবং `T`-তে **Covariant**; কিন্তু `&'a mut T` হলো `T`-তে **Invariant**!

pub struct Context<'s> {
    pub config: &'s str,
}

/// `'cfg: 'ctx` নিশ্চিত করে যে config অন্তত context-এর পুরো সময়কাল ধরে বেঁচে থাকবে।
pub struct Parser<'cfg, 'ctx>
where
    'cfg: 'ctx,
{
    pub context: &'ctx Context<'cfg>,
}

/// `&'a T` Covariant, তাই `&'static str`-কে ছোট lifetime `&'a str` হিসেবে পাস করা যায়।
pub fn shrink_lifetime<'a>(s: &'static str) -> &'a str {
    s
}

fn main() {
    let cfg_str = String::from("timeout=5s");
    let ctx = Context { config: &cfg_str };
    let parser = Parser { context: &ctx };
    println!("Parser config: {}", parser.context.config);
    println!("Shrunk static: {}", shrink_lifetime("global"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_outlives_bound() {
        let s = String::from("cfg");
        let ctx = Context { config: &s };
        let p = Parser { context: &ctx };
        assert_eq!(p.context.config, "cfg");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. কেন `&'a mut T` `T`-তে Invariant? কারণ যদি `&mut &'static str`-কে `&mut &'short str` বানানো
//    যেত, তবে ভেতরে একটি short-lived string লিখে ফেলার পর বাইরের `'static` reference dangling হয়ে যেত!
