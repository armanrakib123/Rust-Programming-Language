//! # 011: Generic Enums (জেনেরিক ইনাম)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Rust-এর সবচেয়ে শক্তিশালী দুটি টাইপ `Option<T>` এবং `Result<T, E>` নিজেই Generic Enum।
//! - Tree, AST, Graph Node, API Response Wrapper এবং State Machine তৈরি করতে Generic Enum অপরিহার্য।
//!
//! ## Core Concepts:
//! - একটি `enum` এক বা একাধিক type parameter (`<T, E>`) নিতে পারে।
//! - Compiler monomorphization-এর মাধ্যমে প্রতিটি concrete type-এর জন্য আলাদা কোড তৈরি করে।

use std::fmt;

/// একটি Generic API Response enum — backend ও microservices-এ ব্যবহৃত হয়।
#[derive(Debug, PartialEq)]
pub enum ApiResponse<T, E> {
    Success { data: T, status_code: u16 },
    Failure { error: E, retryable: bool },
    Loading,
}

impl<T, E> ApiResponse<T, E> {
    /// সফল হলে ভেতরের data-র ওপর একটি ফাংশন apply করে (`Option::map`-এর মতো)।
    pub fn map_data<U, F: FnOnce(T) -> U>(self, f: F) -> ApiResponse<U, E> {
        match self {
            ApiResponse::Success { data, status_code } => ApiResponse::Success {
                data: f(data),
                status_code,
            },
            ApiResponse::Failure { error, retryable } => ApiResponse::Failure { error, retryable },
            ApiResponse::Loading => ApiResponse::Loading,
        }
    }

    pub fn is_success(&self) -> bool {
        matches!(self, ApiResponse::Success { .. })
    }
}

/// Generic Binary Tree — LeetCode/FAANG Tree সমস্যার আদর্শ Rust representation।
#[derive(Debug, PartialEq)]
pub enum BinaryTree<T> {
    Empty,
    Node {
        value: T,
        left: Box<BinaryTree<T>>,
        right: Box<BinaryTree<T>>,
    },
}

impl<T: Ord> BinaryTree<T> {
    pub fn insert(&mut self, new_val: T) {
        match self {
            BinaryTree::Empty => {
                *self = BinaryTree::Node {
                    value: new_val,
                    left: Box::new(BinaryTree::Empty),
                    right: Box::new(BinaryTree::Empty),
                };
            }
            BinaryTree::Node { value, left, right } => {
                if new_val < *value {
                    left.insert(new_val);
                } else if new_val > *value {
                    right.insert(new_val);
                }
            }
        }
    }

    pub fn contains(&self, target: &T) -> bool {
        match self {
            BinaryTree::Empty => false,
            BinaryTree::Node { value, left, right } => {
                if target == value {
                    true
                } else if target < value {
                    left.contains(target)
                } else {
                    right.contains(target)
                }
            }
        }
    }
}

fn main() {
    let resp: ApiResponse<i32, &str> = ApiResponse::Success {
        data: 42,
        status_code: 200,
    };
    let doubled = resp.map_data(|x| x * 2);
    println!("Mapped Response: {:?}", doubled);

    let mut bst = BinaryTree::Empty;
    for v in [10, 5, 15, 3, 7] {
        bst.insert(v);
    }
    println!("BST contains 7: {}, contains 9: {}", bst.contains(&7), bst.contains(&9));
    let _ = fmt::Debug::fmt;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response_map() {
        let ok: ApiResponse<i32, String> = ApiResponse::Success {
            data: 10,
            status_code: 200,
        };
        assert_eq!(
            ok.map_data(|x| x.to_string()),
            ApiResponse::Success {
                data: "10".to_string(),
                status_code: 200
            }
        );
    }

    #[test]
    fn test_generic_bst() {
        let mut tree = BinaryTree::Empty;
        tree.insert("banana");
        tree.insert("apple");
        tree.insert("cherry");
        assert!(tree.contains(&"apple"));
        assert!(!tree.contains(&"mango"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Recursive Generic Enum (`BinaryTree<T>`)-এ অবশ্যই `Box<T>` ব্যবহার করতে হয়, নাহলে
//    compile-time-এ size infinite হয়ে error দেবে।
// 2. Custom `map`/`and_then` মেথড লেখা দেখিয়ে ইন্টারভিউয়ে আপনি Rust-এর functional
//    ergonomics ও ownership transfer সম্পর্কে গভীর ধারণা প্রমাণ করতে পারেন।
