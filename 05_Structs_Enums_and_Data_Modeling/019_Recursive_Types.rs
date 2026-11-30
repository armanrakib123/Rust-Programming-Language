//! # 019: Recursive Types & `Box<T>` Indirection (রিকার্সিভ টাইপ ও AST মডেলিং)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! Compiler-কে প্রতিটি টাইপের stack সাইজ compile-time-এ জানতে হয়। তাই যদি একটি `enum` বা
//! `struct` সরাসরি নিজেকেই ধারণ করে (যেমন `enum List { Cons(i32, List), Nil }`), তবে এর সাইজ
//! অসীম হয়ে যাবে (`E0072: recursive type has infinite size`)!
//! সমাধান: **Indirection** (`Box<T>`, `Rc<T>`, বা `Vec<T>`) ব্যবহার করা, যার সাইজ নির্দিষ্ট (pointer size)।
//!
//! ## Core Concepts:
//! - **Linked List (`Box<Node>`)** এবং **Binary Tree / Expression AST**।
//! - **Arithmetic Expression Evaluator**: Compiler ও Query Engine-এর মূল ভিত্তি।
//! - **Tail-call / Iterative Drop সতর্কতা**: খুব গভীর (যেমন 1,000,000 node) `Box`-ভিত্তিক
//!   Linked List drop করলে recursive `drop()` stack overflow করতে পারে! তাই custom `Drop` লিখে
//!   iterative cleanup করা production best practice।

#[derive(Debug, PartialEq)]
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

impl Expr {
    fn num(n: i64) -> Box<Self> {
        Box::new(Expr::Num(n))
    }

    fn add(lhs: Box<Expr>, rhs: Box<Expr>) -> Box<Self> {
        Box::new(Expr::Add(lhs, rhs))
    }

    fn mul(lhs: Box<Expr>, rhs: Box<Expr>) -> Box<Self> {
        Box::new(Expr::Mul(lhs, rhs))
    }

    fn neg(inner: Box<Expr>) -> Box<Self> {
        Box::new(Expr::Neg(inner))
    }

    /// Recursive AST Evaluation: Time O(N nodes), Space O(H tree height)
    fn eval(&self) -> i64 {
        match self {
            Expr::Num(n) => *n,
            Expr::Add(l, r) => l.eval() + r.eval(),
            Expr::Mul(l, r) => l.eval() * r.eval(),
            Expr::Neg(inner) => -inner.eval(),
        }
    }
}

/// Singly Linked List with Iterative `Drop` (Stack Overflow প্রতিরোধ করে!)
struct ListNode {
    val: i32,
    next: Option<Box<ListNode>>,
}

struct SafeList {
    head: Option<Box<ListNode>>,
}

impl SafeList {
    fn new() -> Self {
        Self { head: None }
    }

    fn push_front(&mut self, val: i32) {
        let new_node = Box::new(ListNode {
            val,
            next: self.head.take(),
        });
        self.head = Some(new_node);
    }
}

impl Drop for SafeList {
    /// Iterative drop: গভীর লিস্ট ধ্বংস করার সময় stack frame জমা হতে দেয় না!
    fn drop(&mut self) {
        let mut current = self.head.take();
        while let Some(mut boxed_node) = current {
            current = boxed_node.next.take();
        }
    }
}

fn main() {
    println!("=== 019: Recursive Types ===");
    // -( (3 + 4) * 5 ) = -35
    let ast = Expr::neg(Expr::mul(Expr::add(Expr::num(3), Expr::num(4)), Expr::num(5)));
    println!("AST: {:?}", ast);
    println!("Evaluated result: {}", ast.eval());

    let mut list = SafeList::new();
    for i in 0..10_000 {
        list.push_front(i);
    }
    println!("Built and safely dropping 10,000-node SafeList!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ast_eval() {
        let e = Expr::add(Expr::num(10), Expr::mul(Expr::num(2), Expr::neg(Expr::num(3))));
        assert_eq!(e.eval(), 4); // 10 + (2 * -3) = 4
    }

    #[test]
    fn test_deep_list_drop_no_stack_overflow() {
        let mut list = SafeList::new();
        for i in 0..50_000 {
            list.push_front(i);
        }
        drop(list); // Iterative Drop কোনো stack overflow ছাড়াই শেষ হয়!
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. "Why does `enum Node { Val(i32, Node) }` fail to compile?"
//    কারণ Rust-এ সব concrete type-এর size compile-time-এ নির্ধারিত হতে হয় (`Sized`)। `Box<Node>`
//    হলো একটি pointer (8 bytes on 64-bit), তাই indirection দিলে size finite হয়।
// 2. **Stack Overflow on Drop**: এটি একটি বিখ্যাত Rust Gotcha ("Too Many Lists")! Default `Drop`
//    recursive হওয়ায় 100,000+ node-এর `Box<Node>` list drop করলে stack overflow হয়—তাই
//    নিজস্ব iterative `impl Drop` লেখা জরুরি।
