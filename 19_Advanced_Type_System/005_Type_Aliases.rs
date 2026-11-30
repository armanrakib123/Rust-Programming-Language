//! # 005: Type Aliases (`type Result<T> = ...`)
//!
//! ## Core Concepts:
//! - Type alias (`type MyResult<T> = std::result::Result<T, AppError>;`) নতুন টাইপ তৈরি করে না,
//!   বরং বড় জেনেরিক টাইপের জন্য একটি সংক্ষিপ্ত নাম দেয় (`std::io::Result<T>`-এর মতো)।
//! - Newtype যেখানে টাইপ-সেফটি দেয়, Type Alias সেখানে শুধু readability বাড়ায়।

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum AppError {
    NotFound,
    Unauthorized,
}

/// Crate-wide Result Alias (যেমন `std::io::Result<T>`)
pub type AppResult<T> = Result<T, AppError>;
pub type RoutingMap = HashMap<String, Vec<String>>;

pub fn find_handler(routes: &RoutingMap, path: &str) -> AppResult<usize> {
    routes
        .get(path)
        .map(|handlers| handlers.len())
        .ok_or(AppError::NotFound)
}

fn main() {
    let mut routes: RoutingMap = HashMap::new();
    routes.insert("/v1/items".into(), vec!["list".into(), "create".into()]);
    println!("Handlers count: {:?}", find_handler(&routes, "/v1/items"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_alias() {
        let routes = RoutingMap::new();
        assert_eq!(find_handler(&routes, "/missing"), Err(AppError::NotFound));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Type alias দিয়ে Orphan Rule বাইপাস করা যায় না, কারণ এটি আসল টাইপেরই অপর নাম মাত্র!
